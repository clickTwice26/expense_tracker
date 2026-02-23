use crate::domain::greeter::greet;
use crate::infrastructure::cargo_api::cargo_version;

pub fn run(name: String) -> anyhow::Result<()> {
    let message = greet(&name);
    println!("{}", message);
    if let Ok(version) = cargo_version() {
        println!("Using {}", version);
    }
    Ok(())
}
