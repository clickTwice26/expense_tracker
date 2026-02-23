mod greet;

use crate::cli::Command;

pub fn dispatch(command: Command) -> anyhow::Result<()> {
    match command {
        Command::Greet { name } => greet::run(name),
    }
}
