// daemon entrypoint

mod cli;
mod clipboard_sync;
mod dbus;
mod pairing;
mod plugins;
mod session;
mod transport;

use clap::Parser;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = cli::Cli::parse();
    match cli.command {
        cli::Command::Run => {
            let t = transport::Transport::start().await?;
            println!("kith node {}", t.id());
            t.accept_loop().await?;
        }
        cli::Command::Pair => {
            let (_priv_key, pub_key) = pairing::keystore::load_or_create()?;
            println!("our public key: {}", hex::encode(pub_key));
        }
        cli::Command::Status => {
            let dir = pairing::keystore::config_dir()?;
            println!("kith config: {}", dir.display());
        }
        cli::Command::Dial { peer } => {
            let t = transport::Transport::start().await?;
            let peer_id: iroh::EndpointId = peer.parse()?;
            println!("our node {}", t.id());
            let conn = t.dial(peer_id).await?;
            println!("dialed {peer_id}");
            clipboard_sync::handle(conn, session::Side::Initiator).await?;
        }
    }
    Ok(())
}
