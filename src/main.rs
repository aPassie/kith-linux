// daemon entrypoint

mod cli;

use clap::Parser;

#[tokio::main]
async fn main() {
    let cli = cli::Cli::parse();
    match cli.command {
        cli::Command::Run => {
            println!("kith starting up");
        }
    }
}
