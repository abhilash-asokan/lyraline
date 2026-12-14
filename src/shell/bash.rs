pub fn init(exe: &str) -> String {
    format!(
        r#"# LyraLine for bash — add to ~/.bashrc:  eval "$(lyraline init bash)"
_lyra_now() {{
  if [[ -n $EPOCHREALTIME ]]; then _lyra_t=${{EPOCHREALTIME//[.,]/}}; else _lyra_t=$((SECONDS * 1000000)); fi
}}

# DEBUG fires before every simple command, including PROMPT_COMMAND's own.
# _lyra_pc marks "inside PROMPT_COMMAND" so other tools' hooks aren't counted.
_lyra_preexec() {{
  [[ -n $COMP_LINE || -n $_lyra_pc ]] && return
  [[ $BASH_COMMAND == _lyra_* ]] && return
  if [[ -z $_lyra_ran ]]; then
    _lyra_ran=1
    _lyra_cmd=$BASH_COMMAND
    _lyra_now; _lyra_start=$_lyra_t
  fi
}}

_lyra_precmd() {{
  local st=$_lyra_status dur=0
  if [[ -n $_lyra_start ]]; then
    _lyra_now; dur=$(( (_lyra_t - _lyra_start) / 1000 ))
  fi
  local jobs_n
  jobs_n=$(jobs -p | wc -l | tr -d ' ')
  if [[ -n $_lyra_ran ]]; then
    PS1="$({exe} prompt --shell bash --status $st --duration-ms $dur --jobs $jobs_n --ran --cmd "$_lyra_cmd")"
  else
    PS1="$({exe} prompt --shell bash --status 0 --jobs $jobs_n)"
  fi
  unset _lyra_start _lyra_cmd _lyra_ran _lyra_pc
}}

trap '_lyra_preexec' DEBUG
PROMPT_COMMAND="_lyra_status=\$?; _lyra_pc=1; ${{PROMPT_COMMAND:+$PROMPT_COMMAND; }}_lyra_precmd"

# Slash commands: /theme opens the theme switcher.
function /theme {{ {exe} theme "$@"; }}
function /stats {{ {exe} stats "$@"; }}
function /mascot {{ {exe} mascot "$@"; }}
function /splash {{ {exe} splash "$@"; }}

# Once per terminal window: nested shells inherit the marker and skip it.
if [[ $- == *i* && -z $LYRALINE_SPLASH_SHOWN ]]; then
  export LYRALINE_SPLASH_SHOWN=1
  {exe} splash --auto
fi
"#
    )
}
