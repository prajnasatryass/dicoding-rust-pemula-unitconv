use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "unitconv", version = "1.0.0", about = None)]
pub struct CLI {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    Convert {
        #[arg(short, long)]
        from: String,
        #[arg(short, long)]
        to: String,
        #[arg(short, long)]
        value: f64,
    },
    List,
    History,
}
