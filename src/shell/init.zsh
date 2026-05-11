# ch — zsh integration
#
# Loaded via: eval "$(ch init zsh)"
#
# Defines the ZLE widget `ch-widget` that opens the picker inline below the
# prompt and inserts the selected entry at the cursor position.
#
# Default binding: Ctrl+Y. Override by setting CH_KEY before sourcing, or
# disable binding entirely with CH_NO_BIND=1.

_ch_widget() {
  emulate -L zsh
  zle -I
  local output
  # The picker writes the chosen entry to fd 3; swap fds so stdout/stderr stay
  # on the tty (ratatui needs them) and we capture only fd 3.
  output=$(ch 3>&1 1>&2 2>&3)
  if [[ -n $output ]]; then
    LBUFFER+=$output
    RBUFFER=""
  fi
  zle reset-prompt
}

zle -N ch-widget _ch_widget

if [[ -z $CH_NO_BIND ]]; then
  bindkey "${CH_KEY:-^Y}" ch-widget
fi
