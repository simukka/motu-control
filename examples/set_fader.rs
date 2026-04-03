/// Sets channel 0's fader to -6 dB on the MOTU device at the given host.
///
/// Usage: cargo run --example set_fader -- 192.168.1.10
use motu_control::MotuClient;

#[tokio::main]
async fn main() -> motu_control::Result<()> {
    let host = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "motu-828es.local".to_string());

    let client = MotuClient::new(host);
    let mixer = client.mixer();
    let channel = mixer.channel(0);

    let before = channel.fader_db().await?;
    println!("Channel 0 fader before: {before:.2} dB");

    channel.set_fader_db(-6.0).await?;
    println!("Channel 0 fader set to -6.00 dB");

    let after = channel.fader_db().await?;
    println!("Channel 0 fader after:  {after:.2} dB");

    Ok(())
}
