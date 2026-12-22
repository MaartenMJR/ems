mod building;
mod charging;
mod comfort;
mod community;
mod demo;
mod feeder;

use clap::{Parser, Subcommand};
use std::net::SocketAddr;

#[derive(Parser)]
#[command(version, about = "Building handover and shared connection capacity")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run a Mietshaus day under a § 14a instruction and print every limit each
    /// device received.
    Building {
        /// The day as one JSON document, for a machine to read.
        #[arg(long)]
        json: bool,
    },
    /// Replay a synthetic community allocation for one authenticated viewer.
    Community {
        #[arg(long, value_enum, default_value_t = community::Viewer::MemberA)]
        viewer: community::Viewer,
        #[arg(long, default_value = "127.0.0.1:8083")]
        listen: SocketAddr,
    },
    /// Serve the read-only synthetic site on loopback.
    Demo {
        #[arg(long, default_value = "127.0.0.1:8081")]
        listen: SocketAddr,
    },
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> anyhow::Result<()> {
    match Cli::parse().command {
        Command::Building { json } => {
            let day = building::run().await?;
            print!("{}", building::render(&day, json)?);
            Ok(())
        }
        Command::Community { viewer, listen } => {
            ems_service::edge::serve_demo(community::router(viewer), listen).await
        }
        Command::Demo { listen } => {
            let (bank, comfort) = tokio::try_join!(charging::Recording::load(), comfort::router())?;
            ems_service::edge::serve_demo(demo::router(bank).merge(comfort), listen).await
        }
    }
}
