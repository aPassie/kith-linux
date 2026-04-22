// daemon entrypoint

mod cli;
mod dbus;
mod pairing;
mod plugins;
mod transport;

use clap::Parser;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = cli::Cli::parse();
    match cli.command {
        cli::Command::Run => {
            let t = transport::Transport::start().await?;
            let _bus = dbus::session().await?;
            println!("kith node {}", t.id());
        }
    }
    Ok(())
}
