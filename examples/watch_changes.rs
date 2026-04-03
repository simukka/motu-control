/// Watches the MOTU datastore for changes and prints each update.
///
/// Uses ETag long-polling so updates are received immediately without
/// constantly hammering the device.
///
/// Usage: cargo run --example watch_changes -- 192.168.1.10 [path]
///
/// `path` defaults to "" (the entire datastore root). Use e.g.
/// `mix/chan/0` to watch only a specific subtree.
use futures_util::StreamExt;
use motu_control::MotuClient;

#[tokio::main]
async fn main() -> motu_control::Result<()> {
    let mut args = std::env::args().skip(1);
    let host = args.next().unwrap_or_else(|| "motu-828es.local".to_string());
    let path = args.next().unwrap_or_default();

    println!("Connecting to {host}, watching path '{path}' …");

    let client = MotuClient::new(host);
    let stream = client.subscribe(path);
    tokio::pin!(stream);

    while let Some(result) = stream.next().await {
        match result {
            Ok(value) => println!("{}", serde_json::to_string_pretty(&value).unwrap()),
            Err(e) => eprintln!("Error: {e}"),
        }
    }

    Ok(())
}
