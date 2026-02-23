pub mod cli;
pub mod commands;
pub mod domain;
pub mod infrastructure;

use cli::Cli;

pub fn run(cli: Cli) -> anyhow::Result<()> {
    commands::dispatch(cli.command)
}
