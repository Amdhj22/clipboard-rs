use arboard::Clipboard;

pub fn read() -> Option<String> {
    let mut ctx = Clipboard::new().ok()?;
    match ctx.get_text() {
        Ok(text) if !text.is_empty() => Some(text),
        _ => None,
    }
}

pub fn write(text: &str) -> anyhow::Result<()> {
    let mut ctx = Clipboard::new()?;
    ctx.set_text(text)?;
    Ok(())
}
