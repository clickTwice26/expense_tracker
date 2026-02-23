use cargo_expense_tracker::{cli, run};

fn main() -> anyhow::Result<()> {
    let cli = cli::parse();
    run(cli)
}
