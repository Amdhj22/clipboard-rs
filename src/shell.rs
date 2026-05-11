//! Shell integration scripts, embedded into the binary so users can install
//! them with `eval "$(ch init <shell>)"`.

use clap::ValueEnum;

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum Shell {
    Zsh,
}

pub fn script(shell: Shell) -> &'static str {
    match shell {
        Shell::Zsh => include_str!("shell/init.zsh"),
    }
}
