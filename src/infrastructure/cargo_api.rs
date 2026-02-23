use std::process::Command;

pub fn cargo_version() -> anyhow::Result<String> {
    let output = Command::new("cargo").arg("--version").output()?;
    if !output.status.success() {
        return Err(anyhow::Error::msg("cargo --version failed"));
    }
    let stdout = String::from_utf8(output.stdout)?;
    Ok(stdout.trim().to_string())
}
