use std::fs::File;
use std::io::{self, IsTerminal, Write};

pub enum TerminalWriter {
    Stdout(io::Stdout),
    #[cfg(unix)]
    Tty(File),
}

impl TerminalWriter {
    pub fn new() -> io::Result<Self> {
        let stdout = io::stdout();
        if stdout.is_terminal() {
            return Ok(TerminalWriter::Stdout(stdout));
        }
        #[cfg(unix)]
        {
            Ok(TerminalWriter::Tty(
                File::options().read(true).write(true).open("/dev/tty")?,
            ))
        }
        #[cfg(not(unix))]
        Ok(TerminalWriter::Stdout(stdout))
    }

    pub fn is_stdout(&self) -> bool {
        matches!(self, TerminalWriter::Stdout(_))
    }
}

impl Write for TerminalWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self {
            TerminalWriter::Stdout(s) => s.write(buf),
            #[cfg(unix)]
            TerminalWriter::Tty(f) => f.write(buf),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self {
            TerminalWriter::Stdout(s) => s.flush(),
            #[cfg(unix)]
            TerminalWriter::Tty(f) => f.flush(),
        }
    }
}
