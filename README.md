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

## ▸ Install in 30 seconds

```sh
git clone https://github.com/abhilash-asokan/lyraline.git
cd lyraline
./install.sh
```

Open a new tab. Say hi to Lyra. 👋

<details>
<summary><b>What the installer does (and the options)</b></summary>

<br>

1. Installs Rust with [rustup](https://rustup.rs), if you don't have it. It asks first.
2. Builds LyraLine and puts the binary in `~/.local/bin/lyraline`.
3. Adds one hook to your `.zshrc`, `.bashrc` or `config.fish`, between `# >>> lyraline >>>` markers.

Running it again is safe: it rebuilds and replaces its own hook.

| Option | What it does |
|---|---|
| `--theme tokyo-neon` | Start with a different theme |
| `--shell bash` | Hook a shell other than your login shell |
| `--with-font` | Also install Terminess Nerd Font (macOS + Homebrew) |
| `--no-hook` | Install the binary only |
| `--yes` | Don't ask before installing Rust (for scripts and CI) |
| `--uninstall` | Remove the binary and the hook. Your XP is kept. |

Set `LYRALINE_PREFIX=/usr/local` to install somewhere other than `~/.local`.

**Manual setup:** run `cargo install --path .`, then add `eval "$(lyraline init zsh)"` to `~/.zshrc`. Use `init bash` for bash, or `lyraline init fish | source` for fish.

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

<br>

## 🎨 Themes

Five built-in palettes. **Miami Vice** is the default. Lyra, the wordmark and the wallpaper all re-skin with each one.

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
</table>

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

`lyraline setup-terminal` writes a config for your terminal app that matches your LyraLine theme, with a synthwave sunset behind your text and a little extra line spacing.

<div align="center">
<img src="assets/readme/background.png" width="640" alt="The miami-vice wallpaper: a striped sunset over a neon grid floor, a city skyline and palm trees">
<br><sub>The wallpaper, drawn by LyraLine in your theme's colours (<code>lyraline background</code>).</sub>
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
| `/stats`, `/mascot`, `/splash` | Shortcuts for the commands below |
| `lyraline splash [--mood hyped]` | Show the startup screen |
| `lyraline mascot [--size 32]` | Preview all five moods in your terminal |
| `lyraline mascot --export ./art` | Save each mood as a PNG, plus an animated GIF |
| `lyraline stats` | Your character sheet |
| `lyraline background [--out FILE] [--size 2560x1600]` | Write the theme's sunset wallpaper |
| `lyraline theme list \| show <name> \| set <name>` | Browse and switch themes from scripts |
| `lyraline setup-terminal <ghostty\|kitty\|wezterm\|iterm2\|warp> [--write]` | Matching terminal config |
| `lyraline init <zsh\|bash\|fish>` | Print the shell hook |

Environment variables: `LYRALINE_THEME` overrides the theme for one shell. `LYRALINE_GRAPHICS=kitty|iterm|halfblock` forces a graphics mode. `LYRALINE_NO_SPLASH=1` skips the splash.

</details>

<br>

## 💬 FAQ

<details><summary><b>Will this slow down my shell?</b></summary><br>No. The prompt costs a few milliseconds, and git is capped at 15 ms with a cached fallback. The splash runs once, when a shell opens. Turn it off with <code>[splash] enabled = false</code>.</details>

<details><summary><b>Does it track me or send anything anywhere?</b></summary><br>No. Your XP lives in <code>~/.local/share/lyraline/state.json</code> on your machine. There are no network calls, ever.</details>

<details><summary><b>Can I cheat by running <code>ls</code> 500 times?</b></summary><br>Technically, yes. Lyra will know, though. Commits, tests and builds are worth 10–15× more anyway.</details>

<details><summary><b>How do I uninstall?</b></summary><br><code>./install.sh --uninstall</code> removes the binary and the shell hook. Your config and XP stay. Delete <code>~/.config/lyraline</code> and <code>~/.local/share/lyraline</code> for a clean slate.</details>

<br>

## 🗺️ Roadmap

- [x] Powerline prompt, splash screen, XP, combos and moods
- [x] Five themes (Miami Vice by default) and custom themes
- [x] Hi-bit mascot, neon wordmark, sunset wallpapers and an animated Ghostty background
- [x] Terminal configs for Ghostty, Kitty, WezTerm, iTerm2 and Warp
- [ ] Bring your own sprite (PNG packs for custom mascots)
- [ ] Achievements (*First Blood*, *Night Owl*, *Green Wall*…)
- [ ] Homebrew tap: `brew install lyraline`
- [ ] PowerShell support for Windows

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
