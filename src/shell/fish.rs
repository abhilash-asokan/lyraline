pub fn init(exe: &str) -> String {
    format!(
        r#"# LyraLine for fish — add to config.fish:  lyraline init fish | source
function __lyra_preexec --on-event fish_preexec
    set -g __lyra_ran 1
    set -g __lyra_cmd $argv[1]
end

function fish_prompt
    set -l st $status
    set -l dur $CMD_DURATION
    set -l jobs_n (count (jobs -p))
    if set -q __lyra_ran
        {exe} prompt --shell fish --status $st --duration-ms $dur --jobs $jobs_n --ran --cmd "$__lyra_cmd"
    else
        {exe} prompt --shell fish --status 0 --jobs $jobs_n
    end
    set -e __lyra_ran
    set -e __lyra_cmd
end

function fish_right_prompt; end

# Slash commands: /theme opens the theme switcher.
for c in theme stats mascot splash
    abbr -a -- /$c "{exe} $c" 2>/dev/null
end

# Once per terminal window: nested shells inherit the marker and skip it.
if status is-interactive; and not set -q LYRALINE_SPLASH_SHOWN
    set -gx LYRALINE_SPLASH_SHOWN 1
    {exe} splash --auto
end
"#
    )
}
