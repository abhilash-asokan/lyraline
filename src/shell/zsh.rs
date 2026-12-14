pub fn init(exe: &str) -> String {
    format!(
        r#"# LyraLine for zsh — add to ~/.zshrc:  eval "$(lyraline init zsh)"
zmodload zsh/datetime 2>/dev/null

_lyra_preexec() {{
  _lyra_start=$EPOCHREALTIME
  _lyra_cmd=$1
  _lyra_ran=1
}}

_lyra_precmd() {{
  local st=$?
  local -i dur=0
  if [[ -n $_lyra_start ]]; then
    (( dur = (EPOCHREALTIME - _lyra_start) * 1000 ))
  fi
  if [[ -n $_lyra_ran ]]; then
    PROMPT="$({exe} prompt --shell zsh --status $st --duration-ms $dur --jobs ${{#jobstates}} --ran --cmd "$_lyra_cmd")"
  else
    PROMPT="$({exe} prompt --shell zsh --status 0 --jobs ${{#jobstates}})"
  fi
  unset _lyra_start _lyra_cmd _lyra_ran
}}

autoload -Uz add-zsh-hook
add-zsh-hook preexec _lyra_preexec
add-zsh-hook precmd _lyra_precmd
RPROMPT=''

# Slash commands: /theme opens the theme switcher.
alias /theme="{exe} theme" /stats="{exe} stats" /mascot="{exe} mascot" /splash="{exe} splash"

# Once per terminal window: nested shells inherit the marker and skip it.
if [[ -o interactive && -z $LYRALINE_SPLASH_SHOWN ]]; then
  export LYRALINE_SPLASH_SHOWN=1
  {exe} splash --auto
fi
"#
    )
}
