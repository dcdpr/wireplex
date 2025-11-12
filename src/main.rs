use clap::{Parser, Subcommand};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
}

#[derive(Parser, Debug)]
struct Options {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {}
