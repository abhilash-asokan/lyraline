<div align="center">

<img src="assets/readme/mascot/miami-vice/moods.gif" width="148" alt="Lyra, the LyraLine mascot, cycling through her moods">

# LyraLine

**Your terminal has a heartbeat now.**

A blazing-fast Powerline prompt with a pixel-art companion who cheers your streaks,<br>
panics at your stack traces, and levels up with you, one command at a time.

[![CI](https://github.com/abhilash-asokan/lyraline/actions/workflows/ci.yml/badge.svg)](https://github.com/abhilash-asokan/lyraline/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/built_with-Rust-FF79C6?style=flat-square&logo=rust&logoColor=white)
![Platforms](https://img.shields.io/badge/macOS_·_Linux-8BE9FD?style=flat-square&logo=apple&logoColor=13111C)
![Shells](https://img.shields.io/badge/zsh_·_bash_·_fish-F1FA8C?style=flat-square&logo=gnubash&logoColor=13111C)
![Prompt](https://img.shields.io/badge/prompt-~4ms-50FA7B?style=flat-square)
![License](https://img.shields.io/badge/license-MIT-BB9AF7?style=flat-square)

[**Install**](#-install-in-30-seconds) · [**Meet Lyra**](#-meet-lyra) · [**The game**](#-your-terminal-is-an-rpg-now) · [**Themes**](#-themes) · [**Config**](#-make-it-yours)

<br>

<img src="assets/readme/hero.png" alt="LyraLine splash screen in the Miami Vice theme: a hi-bit pixel-art anime mascot with aviators, the pixel-script Lyra LINE wordmark, system stats, a sunset-gradient XP bar and activity heatmap, above a two-line pill prompt">

</div>

<br>

> You ran 2,847 commands last month. Nobody noticed.
> **Lyra did.**

<br>

## ✦ What is this?

<table>
<tr>
<td width="33%" valign="top">

### 🫀 She reacts
A hi-bit pixel-art mascot lives in your terminal. A clean build makes her **happy**, a streak gets her **hyped**, a non-zero exit **shocks** her, and after midnight she gets **sleepy**.

</td>
<td width="33%" valign="top">

### ⚔️ You level up
Every command earns XP. Commits, passing tests and builds earn more. Chain successes into **combos**. Watch your **HP hearts** when things go sideways.

</td>
<td width="33%" valign="top">

### ⚡ It's actually fast
A single Rust binary. About 4 ms per prompt, and a strict 15 ms budget for git so a slow repo never makes you wait. Nothing leaves your machine.

</td>
</tr>
</table>

<br>

## ▸ Install in 10 seconds

```sh
curl -fsSL https://raw.githubusercontent.com/abhilash-asokan/lyraline/main/install.sh | bash
```

That downloads a prebuilt binary for macOS (Apple Silicon or Intel) or Linux (x86_64 or ARM), checks its SHA-256, and hooks it into your shell. No Rust needed. Options go after `bash -s --`, for example `… | bash -s -- --theme tokyo-neon`.

**Windows** (PowerShell, beta):

```powershell
irm https://raw.githubusercontent.com/abhilash-asokan/lyraline/main/install.ps1 | iex
```

It installs `lyraline.exe` to `%LOCALAPPDATA%\lyraline\bin`, adds it to your PATH and hooks your PowerShell profile. Use Windows Terminal with a Nerd Font. The prompt, slash commands and the `/theme` picker are supported; the splash animation can't be skipped with a key yet. Windows support is new, so please report anything that looks off.

**Homebrew** (macOS and Linux):

```sh
brew trust --tap abhilash-asokan/lyraline   # recent Homebrew asks before loading third-party taps
brew install abhilash-asokan/lyraline/lyraline
lyraline setup                              # adds the hook for your shell (zsh, bash, fish)
```

**Prefer to build it yourself?**

```sh
git clone https://github.com/abhilash-asokan/lyraline.git
cd lyraline
./install.sh
```

Open a new tab. Say hi to Lyra. 👋

<details>
<summary><b>What the installer does (and the options)</b></summary>

<br>

1. Piped from `curl`: downloads the latest release for your OS and CPU and verifies its checksum. From a clone: installs Rust with [rustup](https://rustup.rs) if you don't have it (it asks first) and builds from source.
2. Puts the binary in `~/.local/bin/lyraline`.
3. Adds one hook to your `.zshrc`, `.bashrc` or `config.fish`, between `# >>> lyraline >>>` markers.

Running it again is safe: it updates the binary and replaces its own hook.

| Option | What it does |
|---|---|
| `--theme tokyo-neon` | Start with a different theme |
| `--shell bash` | Hook a shell other than your login shell |
| `--with-font` | Also install Terminess Nerd Font (macOS + Homebrew) |
| `--no-hook` | Install the binary only |
| `--prebuilt` | From a clone, download the release binary instead of building |
| `--version v0.3.0` | Install a specific release |
| `--yes` | Don't ask before installing Rust (for scripts and CI) |
| `--uninstall` | Remove the binary and the hook. Your XP is kept. |

Set `LYRALINE_PREFIX=/usr/local` to install somewhere other than `~/.local`.

**Manual setup:** run `cargo install --path .`, then add `eval "$(lyraline init zsh)"` to `~/.zshrc`. Use `init bash` for bash, `lyraline init fish | source` for fish, or `Invoke-Expression (& lyraline init powershell | Out-String)` in your PowerShell `$PROFILE`.

</details>

> [!TIP]
> **Use a [Nerd Font](https://www.nerdfonts.com)** (Terminess, 3270, JetBrainsMono or MesloLGS NF) at 16–18pt for the full pixel look. No Nerd Font? Set `icons = "plain"`.

> [!IMPORTANT]
> **Already using oh-my-zsh themes, powerlevel10k or starship?** Turn them off first, or they'll overwrite the prompt. **On Warp?** Enable *Settings → Appearance → Prompt → Shell prompt (PS1)*.

<br>

## ✦ Meet Lyra

She takes her colors from your theme, and her face from how your session is going.

<div align="center">
<table>
<tr>
<td align="center"><img src="assets/readme/mascot/miami-vice/idle.png" width="96"><br><b>idle</b><br><code>(・ω・)</code></td>
<td align="center"><img src="assets/readme/mascot/miami-vice/happy.png" width="96"><br><b>happy</b><br><code>(◕‿◕)</code></td>
<td align="center"><img src="assets/readme/mascot/miami-vice/hyped.png" width="96"><br><b>hyped</b><br><code>(★ω★)</code></td>
<td align="center"><img src="assets/readme/mascot/miami-vice/shocked.png" width="96"><br><b>shocked</b><br><code>(⊙_⊙;)</code></td>
<td align="center"><img src="assets/readme/mascot/miami-vice/sleepy.png" width="96"><br><b>sleepy</b><br><code>(－ω－)zZ</code></td>
</tr>
<tr>
<td align="center"><sub>waiting for you</sub></td>
<td align="center"><sub>3+ combo, or a commit,<br>test or build just passed</sub></td>
<td align="center"><sub>10+ combo</sub></td>
<td align="center"><sub>something failed<br>(she gets over it in 15 min)</sub></td>
<td align="center"><sub>midnight to 5am</sub></td>
</tr>
</table>
</div>

In the prompt she appears as a kaomoji. On the splash screen she's real pixel art, drawn fresh at whatever size fits your window: true graphics (with a glowing neon wordmark) in Ghostty, Kitty, WezTerm and iTerm2, and crisp `▀▄` half-blocks (with a hand-drawn pixel wordmark) everywhere else.

<br>

## ⚔️ Your terminal is an RPG now

<div align="center">
<img src="assets/readme/session.png" width="760" alt="A terminal session: a build extends a 12x combo, failing tests trigger CRITICAL HIT, then fixed tests and a commit trigger LEVEL UP">
</div>

<br>

<table>
<tr>
<td valign="top" width="50%">

**XP table**

| You… | XP |
|---|---|
| run any command that exits 0 | **+1** |
| `git commit` | **+15** |
| `git push` | **+10** |
| pass tests (`cargo test`, `npm test`, `pytest`, `sf apex run test`, …) | **+10** |
| build or deploy (`cargo build`, `xcodebuild`, `sf project deploy`, …) | **+8** |
| keep a combo going | **+1** per 5 in a row (max +5) |
| first win of a streak day | **+2** per day in a row (max +20) |

</td>
<td valign="top" width="50%">

**Combo tiers**

| Streak | Callout |
|---|---|
| 3 | `COMBO!` |
| 5 | `NICE COMBO!` |
| 10 | `UNSTOPPABLE!` |
| 25 | `GODLIKE!` |
| 50 | `LEGENDARY!!` |

A failure breaks the combo. Ctrl-C doesn't: stopping something yourself isn't a mistake. 💔 Failing tests land a **`CRITICAL HIT!`**.

</td>
</tr>
</table>

- **HP hearts** (♥♥♥♥♡) show how your last 5 commands went.
- **Levels:** level *L* takes `25·L·(L−1)` XP in total, so LV10 is a solid week and LV30 is a lifestyle.
- **`lyraline stats`** shows your character sheet: level, clean-run rate, best combo, commits, tests, builds and a 14-day XP heatmap.
- **Retro chimes** (optional, macOS): a sound when a long command finishes, and a fanfare when you level up. Turn on `[audio] enabled = true`.

### 🏆 Achievements, quests and sidekicks

- **Day streaks**: every day with at least one successful command extends your streak. From 3 days it shows in the prompt (`7d`), the first win of each day pays a bonus, and missing a day starts it over. Your existing history counts.
- **35 achievements** in bronze ●, silver ◆ and gold ★ unlock as you work, six of them secret until you stumble on them: *Hello, World* (first commit), *Bug Slayer* (turn failing tests green), *Night Owl* (push between midnight and 4 am), *Living Dangerously* (force-push), *Marathon* (a 10-minute command), *Godlike* (25x combo), *On a Roll* (a 7-day streak, then 30 and 100), *Commit Legend* (1,000 commits), stack ones like *Cloud Deploy* (a Salesforce deploy), *Apple Orchard* (an Xcode build) and *Polyglot* (three stacks), level milestones and more. `/achievements` lists them, locked ones included.
- **A daily quest**: one goal a day (*commit 3 times*, *reach a 25x combo*, …) for bonus XP. `/quest` shows your progress, and today's quest is on the splash.
- **Profile card**: `lyraline card` draws an SVG of Lyra and your stats for your GitHub profile README. `lyraline card --publish` commits it to your profile repo (`you/you`) with the GitHub CLI, and `[card] auto = true` refreshes it once a day.
- **Show it off**: `lyraline share` saves a 1200×630 image of Lyra (in today's outfit), the neon wordmark and your numbers on the theme's synthwave sunset.
- **Weekly recap**: `/recap` sums up your last 7 days, and `lyraline recap --png recap.png` turns it into a shareable card. It shows on the splash on Mondays.
- **Sidekicks**: Lyra brings a companion: **Byte** the sarcastic cyber-cat, **Pixel** or **Kit**. Pick one with `/companion pixel`, or `/companion none`.
- **Ask Lyra** (opt-in, Claude API): `/lyra why is this slow?`, `/lyra fix` after a failure (the fix lands on your next prompt line for you to run), or `/lyra today` for an end-of-day recap.
- **Moods on demand**: `/mood hyped` forces a mood for an hour, `/mood auto` hands control back.
- **Bring your own mascot**: `lyraline sprite init robo` copies Lyra's five moods into `~/.config/lyraline/sprites/robo/` as PNGs. Redraw them in any pixel editor (any size; transparent is background; missing moods fall back to `idle.png`), then `lyraline sprite use robo`. Your sprite shows up on the splash, in `/mascot`, `share`, `card` and the recap. `lyraline sprite use lyra` brings her back.
- **Outfits**: a Santa hat in December, a witch hat in October, sakura in spring, and a party hat on your birthday (`[mascot] birthday = "MM-DD"`).
- **Tiny animations**: a one-line flourish when you level up, unlock an achievement or finish a quest, plus the odd ambient one. `lyraline animate all` plays them all. Any key skips.

<br>

## 🎨 Themes

Eight built-in themes. **Miami Vice** is the default. Lyra, the wordmark and the prompt re-skin with each one, and each theme has its own wallpaper scene (below).

<p align="center"><img src="assets/readme/theme-miami-vice.png" width="560" alt="miami-vice theme"><br><b>miami-vice</b> · flamingo pink, aqua and sunset gold on a neon night</p>

<table>
<tr>
<td><img src="assets/readme/theme-sakura-cyber.png" alt="sakura-cyber theme"><p align="center"><b>sakura-cyber</b> · neon pink and cyber cyan on void indigo</p></td>
<td><img src="assets/readme/theme-tokyo-neon.png" alt="tokyo-neon theme"><p align="center"><b>tokyo-neon</b> · rain-soaked violet, electric blue and amber</p></td>
</tr>
<tr>
<td><img src="assets/readme/theme-mecha-hud.png" alt="mecha-hud theme"><p align="center"><b>mecha-hud</b> · cockpit purple, sync green and warning orange</p></td>
<td><img src="assets/readme/theme-gameboy-pocket.png" alt="gameboy-pocket theme"><p align="center"><b>gameboy-pocket</b> · four shades of 1989 handheld green</p></td>
</tr>
<tr>
<td><img src="assets/readme/theme-shinobi-dusk.png" alt="shinobi-dusk theme"><p align="center"><b>shinobi-dusk</b> · blazing orange and twilight navy over a hidden village</p></td>
<td><img src="assets/readme/theme-spirit-forest.png" alt="spirit-forest theme"><p align="center"><b>spirit-forest</b> · moss green, firefly gold and fog</p></td>
</tr>
<tr>
<td><img src="assets/readme/theme-magical-starlight.png" alt="magical-starlight theme"><p align="center"><b>magical-starlight</b> · magical-girl lilac, starlight pink and candy gold</p></td>
<td></td>
</tr>
</table>

**Wallpapers.** Every built-in theme comes with its own painted wallpaper. `lyraline setup-terminal` sets it as your terminal background (Warp, Ghostty, Kitty, WezTerm, iTerm2), and switching theme swaps it.

<table>
<tr>
<td><img src="assets/wallpapers/miami-vice.jpg" alt="miami-vice wallpaper: synthwave sunset over a neon city, a grid sea and palm trees"><p align="center"><b>miami-vice</b> · neon sunset over the bay</p></td>
<td><img src="assets/wallpapers/tokyo-neon.jpg" alt="tokyo-neon wallpaper: night skyline across the water under a full moon, lit towers reflected"><p align="center"><b>tokyo-neon</b> · city lights over the bay at full moon</p></td>
</tr>
<tr>
<td><img src="assets/wallpapers/sakura-cyber.jpg" alt="sakura-cyber wallpaper: cherry blossoms framing a snowy peak and a full moon over a lake"><p align="center"><b>sakura-cyber</b> · cherry blossoms, a snowy peak and the moon</p></td>
<td><img src="assets/wallpapers/mecha-hud.jpg" alt="mecha-hud wallpaper: view from a spaceship cockpit, holographic HUD over a planet at night"><p align="center"><b>mecha-hud</b> · cockpit HUD over a planet</p></td>
</tr>
<tr>
<td><img src="assets/wallpapers/gameboy-pocket.jpg" alt="gameboy-pocket wallpaper: green pixel-art lake among mountains at sunset, with a jetty"><p align="center"><b>gameboy-pocket</b> · pixel lake in four-shade green</p></td>
<td><img src="assets/wallpapers/shinobi-dusk.jpg" alt="shinobi-dusk wallpaper: hillside village of tiled roofs, lanterns and bridges under a huge moon"><p align="center"><b>shinobi-dusk</b> · village of lanterns at moonrise</p></td>
</tr>
<tr>
<td><img src="assets/wallpapers/spirit-forest.jpg" alt="spirit-forest wallpaper: sunbeams through a misty pine forest, fireflies along a path"><p align="center"><b>spirit-forest</b> · sunbeams through a misty forest</p></td>
<td><img src="assets/wallpapers/magical-starlight.jpg" alt="magical-starlight wallpaper: fairy-tale castle on pink clouds under a crescent moon and shooting stars"><p align="center"><b>magical-starlight</b> · a castle in the clouds</p></td>
</tr>
</table>

**Make one from your own colours:** `lyraline theme new mine --primary "#ff3ea5" --secondary "#00e5ff" --accent "#ffd319"` derives the rest of the palette (and Lyra's colours) for you. Terminal configs LyraLine wrote before are re-themed when you switch (`[terminal] sync = false` to stop that).

Type **`/theme`** at the prompt to open the switcher: arrow keys (or `j`/`k`, or `1`–`9`) move through the themes while Lyra and your prompt preview each one live, Enter applies, Esc cancels. `/stats`, `/mascot` and `/splash` work the same way in zsh, bash and fish.

```sh
lyraline theme                   # the same switcher as /theme
lyraline theme list              # swatches for every theme
lyraline theme show tokyo-neon   # preview before you commit
lyraline theme set tokyo-neon
```

**Make your own:** copy any file from [`themes/`](themes) to `~/.config/lyraline/themes/<name>.toml` and change the hex codes. Optional keys (`hair`, `hair2`, `eyes`, `skin`, `mouth`, `blush`, `clothes`, `warm`) recolor Lyra herself and the sunset.

<br>

## 🖥️ Your terminal, dressed to match

`lyraline setup-terminal` writes a config for your terminal app that matches your LyraLine theme, with the theme's wallpaper behind your text and a little extra line spacing.

<div align="center">
<img src="assets/wallpapers/miami-vice.jpg" width="640" alt="The miami-vice wallpaper: a synthwave sunset over a neon city, a grid sea and palm trees">
<br><sub>The miami-vice wallpaper. Each built-in theme has its own; themes you make get a scene drawn in their colours (<code>lyraline background</code>).</sub>
</div>

<br>

| Terminal | Background | Graphics |
|---|---|---|
| **Ghostty** | **animated**: a shader draws the sunset live (twinkling stars, scrolling sun stripes, a grid flowing towards you), only behind the text. Or the still wallpaper. | Kitty protocol |
| **Kitty** | wallpaper, tinted | Kitty protocol |
| **WezTerm** | wallpaper, dimmed | Kitty protocol |
| **iTerm2** | wallpaper, blended (Dynamic Profile, loads automatically) | OSC 1337 |
| **Warp** | wallpaper in a custom theme | half-blocks |
| VS Code, Terminal.app, tmux, SSH | theme colours; the prompt just works | half-blocks |

```sh
lyraline setup-terminal ghostty           # print it
lyraline setup-terminal ghostty --write   # write it (plus wallpaper and shader) and show how to include it
lyraline background --out sunset.png      # just the wallpaper, any size
```

<br>

## ⚡ Fast, honestly measured

| | per prompt |
|---|---|
| outside a git repo | **~4 ms** (about 2 ms of that is the OS starting the process) |
| inside a git repo | **~11 ms** (mostly `git status`) |
| a huge or slow repo | **never more than the 15 ms budget** |

*Measured on an M2 Pro, including process start.*

How it stays fast:

- The branch name is read straight from `.git/HEAD`, with no subprocess.
- `git status` runs on its own thread. If it misses the budget, the prompt shows the last cached status (marked ⏳) and a background refresh warms the cache for next time.
- Stack detection (Swift, Node, Python, Rust, Go, Docker, your Salesforce org alias, and AI agents like Claude Code) is pure file and environment checks.

<br>

## ⚙️ Make it yours

`~/.config/lyraline/config.toml`. Every key is optional.

```toml
theme = "miami-vice"
icons = "nerd"                # "plain" if you have no Nerd Font

[mascot]
name = "Lyra"                 # rename your companion
companion = "byte"            # byte, pixel, kit or none
seasonal = true               # holiday outfits
birthday = ""                 # "MM-DD": party hat on that day
sprite = ""                   # a pack in ~/.config/lyraline/sprites/ instead of Lyra

[prompt]
timeout_ms = 15               # git status budget
dir_depth = 3                 # path segments to show
min_duration_ms = 2000        # show command time above this
show_time = false
add_newline = true            # blank line between prompts

[splash]
enabled = true                # the splash on new shells
scale = 0                     # 0 = fit the window, 1 = small, 2 = big
hints = true                  # command cheat-sheet (theme switching etc.)
animate = true                # Lyra blinks, the wordmark flickers (any key skips)

[animations]
enabled = true                # level-up / achievement / quest flourishes
ambient = true                # the odd little animation after a command
every_min = 20                # minutes between ambient ones

[terminal]
sync = true                   # re-theme terminal configs when the theme changes

[card]
repo = ""                     # where --publish commits it; empty = your profile repo
auto = false                  # re-publish once a day (needs gh, signed in)

[update]
check = true                  # look for a new release once a day; a new shell offers to update

[ai]
enabled = false               # /lyra: opt-in, sends your question to the Claude API
model = "claude-opus-5-5"

[audio]
enabled = false
min_duration_s = 10
```

<details>
<summary><b>All commands</b></summary>

<br>

| Command | |
|---|---|
| `/theme` or `lyraline theme` | Interactive theme switcher with live preview |
| `/help` or `lyraline commands` | List every slash command |
| `/stats`, `/mascot`, `/splash`, `/quest`, `/recap`, `/achievements` | Shortcuts for the commands below |
| `/mood <idle\|happy\|hyped\|shocked\|sleepy\|auto>` | Force Lyra's mood for an hour |
| `/companion <byte\|pixel\|kit\|none>` | Pick a sidekick |
| `/lyra <question>` or `lyraline ask` | Ask Lyra via the Claude API (opt-in). Pipe output in: `cargo build 2>&1 \| lyraline ask why` |
| `/lyra fix` | Why the last command failed, plus one command to fix it: zsh puts it on your prompt line, bash one ↑ away. It never runs by itself. Pipe the error in for a better answer: `npm test 2>&1 \| /lyra fix` |
| `/lyra today` | An end-of-day recap in Lyra's voice (sends today's counts, no commands) |
| `/config` | Open the config in `$EDITOR` |
| `lyraline setup [--shell zsh\|bash\|fish\|powershell] [--undo]` | Add the shell hook (after `brew install`), or remove it |
| `lyraline update [--check]` | Update to the latest release, the way you installed it (Homebrew, install script or Windows) |
| `/doctor` or `lyraline doctor` | Check the hook, font, terminal, speed and config, and say how to fix what's off |
| `/reload` | Reload LyraLine in this shell after an update |
| `lyraline recap [--png FILE]` | Your week, in the terminal or as a card |
| `lyraline card [--out FILE] [--publish [--repo owner/name]]` | SVG stats card for your GitHub profile |
| `lyraline sprite [list \| init <name> \| use <name>]` | Custom mascot sprite packs |
| `lyraline share [--out FILE]` | A 1200×630 image of Lyra and your stats on the theme's sunset, made for posting |
| `lyraline animate [levelup\|achievement\|quest\|star\|walk\|wave\|eq\|all]` | Play the animations |
| `lyraline theme new <name> --primary C --secondary C [--accent C]` | Generate a theme from your colours |
| `lyraline splash [--mood hyped]` | Show the startup screen |
| `lyraline mascot [--size 32]` | Preview all five moods in your terminal |
| `lyraline mascot --export ./art` | Save each mood as a PNG, plus an animated GIF |
| `lyraline stats` | Your character sheet |
| `lyraline background [--out FILE] [--size 2560x1600]` | Write the theme's sunset wallpaper |
| `lyraline theme list \| show <name> \| set <name>` | Browse and switch themes from scripts |
| `lyraline setup-terminal <ghostty\|kitty\|wezterm\|iterm2\|warp> [--write]` | Matching terminal config |
| `lyraline init <zsh\|bash\|fish\|powershell>` | Print the shell hook |

Environment variables: `LYRALINE_THEME` overrides the theme for one shell. `LYRALINE_GRAPHICS=kitty|iterm|halfblock` forces a graphics mode. `LYRALINE_NO_SPLASH=1` skips the splash. `LYRALINE_NO_ANIM=1` turns off animations. [`NO_COLOR`](https://no-color.org) turns off colours (the splash falls back to text, and heatmaps to ░▒▓█).

</details>

<br>

## 💬 FAQ

<details><summary><b>Will this slow down my shell?</b></summary><br>No. The prompt costs a few milliseconds, and git is capped at 15 ms with a cached fallback. The splash runs once, when a shell opens. Turn it off with <code>[splash] enabled = false</code>.</details>

<details><summary><b>Does it track me or send anything anywhere?</b></summary><br>No. Your XP, achievements and quests live in <code>~/.local/share/lyraline/state.json</code> on your machine. Once a day LyraLine asks GitHub for the latest release version (one request, nothing about you sent; <code>[update] check = false</code> or <code>LYRALINE_NO_UPDATE_CHECK=1</code> turns it off). Two other things talk to the network, and both are off until you turn them on. <code>lyraline card --publish</code> (or <code>[card] auto</code>) commits your stats card to a GitHub repo of yours through the GitHub CLI. <code>/lyra</code> is off until you set <code>[ai] enabled = true</code>; it then sends your question, anything you pipe into it, and your last command and its exit code to the Claude API, using <code>ANTHROPIC_API_KEY</code> or your <code>ant auth login</code> session.</details>

<details><summary><b>Can I cheat by running <code>ls</code> 500 times?</b></summary><br>Technically, yes. Lyra will know, though. Commits, tests and builds are worth 10–15× more anyway.</details>

<details><summary><b>Something looks wrong.</b></summary><br>Run <code>lyraline doctor</code>. It checks the shell hook, conflicting prompt themes, your font, terminal, prompt speed and config, and prints the fix for anything that's off.</details>

<details><summary><b>How do I update?</b></summary><br>LyraLine checks for a new release once a day. When there is one, the next new terminal window asks <i>Update now? [Y/n/s]</i>: Enter updates, <code>n</code> asks again tomorrow, <code>s</code> skips that version. Or run <code>lyraline update</code> any time. It uses whatever you installed with: <code>brew upgrade</code> for Homebrew, the install script for the curl one-liner, <code>install.ps1</code> on Windows. Built from source? <code>git pull && ./install.sh</code>.</details>

<details><summary><b>How do I uninstall?</b></summary><br><code>./install.sh --uninstall</code> (or <code>curl -fsSL https://raw.githubusercontent.com/abhilash-asokan/lyraline/main/install.sh | bash -s -- --uninstall</code>) removes the binary and the shell hook. Your config and XP stay. Delete <code>~/.config/lyraline</code> and <code>~/.local/share/lyraline</code> for a clean slate.</details>

<br>

## 🗺️ Roadmap

- [x] Powerline prompt, splash screen, XP, combos and moods
- [x] Five themes (Miami Vice by default) and custom themes
- [x] Hi-bit mascot, neon wordmark, sunset wallpapers and an animated Ghostty background
- [x] Terminal configs for Ghostty, Kitty, WezTerm, iTerm2 and Warp
- [x] Achievements, daily quests, weekly recaps and sidekicks
- [x] Seasonal outfits and in-terminal animations
- [x] `/lyra`: ask your mascot (Claude API, opt-in)
- [x] Bring your own sprite (PNG packs for custom mascots)
- [x] Prebuilt binaries, a one-line installer and a Homebrew tap
- [x] PowerShell and Windows (beta)

Ideas welcome. [Open an issue](https://github.com/abhilash-asokan/lyraline/issues).

<br>

## 🛠️ Contributing

```sh
cargo test                     # unit tests
cargo run -- mascot --size 32  # see your changes
scripts/readme-art/gen.sh      # regenerate every README image from real output
```

> [!NOTE]
> **Human contributors only.** AI tools are welcome as helpers, but never as credited authors. `./install.sh` turns on a git hook that strips AI co-author lines and rejects AI author identities, and CI checks every commit. Rules for AI agents are in [`AGENTS.md`](AGENTS.md).

Every image in this README is real LyraLine output, rendered by `scripts/readme-art/gen.sh`. If you change how something looks, regenerate the images and they'll stay accurate.

The neon wordmark is traced from [Yellowtail](https://fonts.google.com/specimen/Yellowtail) (Apache 2.0) and [Michroma](https://fonts.google.com/specimen/Michroma) (OFL 1.1) by `scripts/logo/render-logo.mjs`.

<br>

<div align="center">

<img src="assets/readme/mascot/miami-vice/happy.png" width="56"><br>
<sub>MIT licensed · made with ♥ and a lot of non-zero exit codes</sub>

</div>
