use std::io::Write;
use std::process::{Command, Stdio};

use crate::models::ClipEntry;

pub fn pick(entries: &[ClipEntry]) -> anyhow::Result<Option<String>> {
    let display: Vec<String> = entries
        .iter()
        .map(|e| e.text.lines().collect::<Vec<_>>().join(" ↵ "))
        .collect();

    let mut child = Command::new("fzf")
        .args(["--read0", "--ansi"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|_| anyhow::anyhow!("fzf not found. Install with: brew install fzf"))?;

    {
        let stdin = child
            .stdin
            .as_mut()
            .ok_or_else(|| anyhow::anyhow!("failed to open fzf stdin"))?;
        for line in &display {
            write!(stdin, "{line}\0")?;
        }
    }

    let output = child.wait_with_output()?;

    match output.status.code() {
        Some(0) => {
            let selected_display = String::from_utf8_lossy(&output.stdout).trim().to_string();
            let original = display
                .iter()
                .zip(entries.iter())
                .find(|(d, _)| d.as_str() == selected_display)
                .map(|(_, e)| e.text.clone());
            Ok(original)
        }
        Some(1) | Some(130) => Ok(None),
        _ => anyhow::bail!("fzf exited with {:?}", output.status),
    }
}
