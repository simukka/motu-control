# motu-control

An async Rust library for controlling the **MOTU 828ES** (and compatible MOTU AVB audio interfaces) via the [MOTU AVB HTTP/JSON API](https://cdn-data.motu.com/downloads/audio/AVB/docs/MOTU%20AVB%20Web%20API.pdf).

## Features

- **Raw datastore access** — GET and PATCH any parameter by path
- **High-level helpers** — typed access to channels, aux sends, routing, and EQ
- **ETag long-polling** — subscribe to device state changes as an async `Stream`
- **Async-first** — built on `tokio` and `reqwest`; `MotuClient` is `Clone + Send + Sync`

## Quick start

```toml
# Cargo.toml
[dependencies]
motu-control = "0.1"
tokio = { version = "1", features = ["full"] }
```

```rust
use motu_control::MotuClient;

#[tokio::main]
async fn main() -> motu_control::Result<()> {
    // Connect by IP or hostname (mDNS names like "motu-828es.local" work too)
    let client = MotuClient::new("192.168.1.10");

    // --- High-level API ---

    let mixer = client.mixer();

    // Set channel 0 fader to -6 dB
    mixer.channel(0).set_fader_db(-6.0).await?;

    // Read channel 1 fader
    let db = mixer.channel(1).fader_db().await?;
    println!("Channel 1 fader: {db:.1} dB");

    // Mute channel 2
    mixer.channel(2).set_mute(true).await?;

    // Aux send: channel 0 → aux bus 1 at -12 dB
    mixer.aux_send(1, 0).set_send_db(-12.0).await?;

    // EQ: boost highs on channel 0
    use motu_control::{EqBand, EqBandType};
    let eq = EqBand::new(client.clone(), 0, EqBandType::HighShelf);
    eq.set_freq(10_000.0).await?;
    eq.set_gain_db(3.0).await?;
    eq.set_enabled(true).await?;

    // Routing: assign input 0 to output slot 0
    client.routing().set_output_source(0, 0, 0).await?;

    // --- Raw datastore access ---

    // Read a value
    let val = client.get("mix/chan/0/fader").await?;
    println!("raw fader: {val}");

    // Write a value
    client.patch("mix/chan/0/fader", serde_json::json!({"value": 1.0})).await?;

    Ok(())
}
```

## Watching for changes (long polling)

```rust
use futures_util::StreamExt;
use motu_control::MotuClient;

#[tokio::main]
async fn main() -> motu_control::Result<()> {
    let client = MotuClient::new("192.168.1.10");

    // Subscribe to any path — "" watches the entire datastore
    let stream = client.subscribe("mix/chan/0");
    tokio::pin!(stream);

    while let Some(result) = stream.next().await {
        match result {
            Ok(value) => println!("{}", serde_json::to_string_pretty(&value).unwrap()),
            Err(e) => eprintln!("Error: {e}"),
        }
    }

    Ok(())
}
```

## API overview

### `MotuClient`

| Method | Description |
|---|---|
| `new(host)` | Connect to device at IP or hostname |
| `get(path)` | Read a datastore subtree or leaf |
| `patch(path, value)` | Write a value |
| `get_with_etag(path)` | Read + return current ETag |
| `subscribe(path)` | `Stream` of changed values (long-polling) |
| `mixer()` | High-level `MixerHandle` |
| `routing()` | High-level `RoutingGrid` |

### `MixerHandle`

| Method | Description |
|---|---|
| `channel(n)` | `Channel` for input channel `n` (zero-based) |
| `aux_send(aux, ch)` | `AuxSend` for aux bus `aux`, source channel `ch` |

### `Channel`

`fader_db`, `set_fader_db`, `fader`, `set_fader`, `mute`, `set_mute`, `pan`, `set_pan`, `solo`, `set_solo`

### `AuxSend`

`send_db`, `set_send_db`, `send`, `set_send`

### `EqBand` (`EqBandType`: `LowShelf`, `Peak`, `HighShelf`, `LowPass`, `HighPass`)

`enabled`, `set_enabled`, `freq`, `set_freq`, `gain_db`, `set_gain_db`, `bandwidth`, `set_bandwidth`

### `RoutingGrid`

`get_all`, `get_output_source(out, slot)`, `set_output_source(out, slot, source)`

## Examples

```
cargo run --example set_fader -- 192.168.1.10
cargo run --example watch_changes -- 192.168.1.10 mix/chan/0
```

## License

MIT
