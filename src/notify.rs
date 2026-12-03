use anyhow::{bail, Result};

pub fn notify(title: &str, message: &str) -> Result<()> {
    #[cfg(target_os = "macos")]
    {
        use anyhow::Context;
        use std::process::Command;

        let script = format!(
            "display notification {} with title {}",
            apple_script_string(message),
            apple_script_string(title)
        );
        let status = Command::new("osascript")
            .args(["-e", &script])
            .status()
            .context("failed to launch osascript")?;
        if !status.success() {
            bail!("osascript returned non-zero status: {status}");
        }
        Ok(())
    }

    #[cfg(not(target_os = "macos"))]
    {
        let _ = (title, message);
        bail!("desktop notifications are currently supported only on macOS")
    }
}

#[cfg(any(target_os = "macos", test))]
fn apple_script_string(value: &str) -> String {
    let escaped = value.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{escaped}\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_quotes_and_backslashes() {
        assert_eq!(apple_script_string("a\\b \"c\""), "\"a\\\\b \\\"c\\\"\"");
    }
}
