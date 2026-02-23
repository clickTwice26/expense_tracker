use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "cargo-expense-tracker")]
#[command(about = "Expense tracker as a Cargo subcommand")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    Greet {
        name: String,
    },
}

pub fn parse() -> Cli {
    Cli::parse()
}
