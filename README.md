<div align="center">

<img src="assets/readme/mascot/miami-vice/moods.gif" width="148" alt="Lyra, the LyraLine mascot, cycling through her moods">

# LyraLine

**Your terminal has a heartbeat now.**

A blazing-fast Powerline prompt with a pixel-art companion who cheers your streaks,<br>
panics at your stack traces, and levels up with you, one command at a time.

[![CI](https://github.com/abhilash-asokan/lyraline/actions/workflows/ci.yml/badge.svg)](https://github.com/abhilash-asokan/lyraline/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/abhilash-asokan/lyraline?style=flat-square&color=FF3EA5&label=release)](https://github.com/abhilash-asokan/lyraline/releases/latest)
![Rust](https://img.shields.io/badge/built_with-Rust-FF79C6?style=flat-square&logo=rust&logoColor=white)
![Platforms](https://img.shields.io/badge/macOS_·_Linux_·_Windows-8BE9FD?style=flat-square&logoColor=13111C)
![Shells](https://img.shields.io/badge/zsh_·_bash_·_fish_·_PowerShell-F1FA8C?style=flat-square&logo=gnubash&logoColor=13111C)
![Prompt](https://img.shields.io/badge/prompt-~4ms-50FA7B?style=flat-square)
![License](https://img.shields.io/badge/license-MIT-BB9AF7?style=flat-square)

[**Install**](#-install) · [**Meet Lyra**](#-meet-lyra) · [**The game**](#%EF%B8%8F-your-terminal-is-an-rpg-now) · [**Mini-game**](#%EF%B8%8F-mini-game-kikos-frost-blade) · [**Themes**](#-eight-themes-eight-worlds) · [**Config**](#%EF%B8%8F-make-it-yours) · [**FAQ**](#-faq)

<br>

<img src="assets/readme/hero.png" alt="LyraLine splash screen in the Miami Vice theme: a hi-bit pixel-art anime mascot with aviators, the pixel-script Lyra LINE wordmark, system stats, a sunset-gradient XP bar and activity heatmap, above a two-line pill prompt">

<br><br>

<i>You ran 2,847 commands last month. Nobody noticed.</i><br>
<b>Lyra did.</b>

</div>

<br>

## 🚀 Install

```sh
curl -fsSL https://raw.githubusercontent.com/abhilash-asokan/lyraline/main/install.sh | bash
```

Open a new tab and say hi to Lyra. 👋 That one line downloads a prebuilt binary for macOS (Apple Silicon or Intel) or Linux (x86_64 or ARM), checks its SHA-256 and hooks it into your shell. No Rust needed.

<table>
<tr>
<td width="50%" valign="top">

**🍺 Homebrew** (macOS, Linux)

```sh
brew trust --tap abhilash-asokan/lyraline
brew install abhilash-asokan/lyraline/lyraline
lyraline setup
```

<sub>Recent Homebrew asks you to trust third-party taps first. <code>lyraline setup</code> adds the hook for zsh, bash or fish.</sub>

</td>
<td width="50%" valign="top">

**🪟 Windows** (PowerShell, beta)

```powershell
irm https://raw.githubusercontent.com/abhilash-asokan/lyraline/main/install.ps1 | iex
```

<sub>Installs to <code>%LOCALAPPDATA%\lyraline\bin</code>, adds it to your PATH and hooks your PowerShell profile. Use Windows Terminal with a Nerd Font. The prompt, slash commands and <code>/theme</code> work; the splash can't be skipped with a key yet. Windows support is new, so please report anything odd.</sub>

</td>
</tr>
</table>

> [!TIP]
> **Use a [Nerd Font](https://www.nerdfonts.com)** (Terminess, 3270, JetBrainsMono or MesloLGS NF) at 16–18pt for the full pixel look. No Nerd Font? Set `icons = "plain"`.

> [!IMPORTANT]
> **Using oh-my-zsh themes, powerlevel10k or starship?** Turn them off first, or they'll overwrite the prompt. **On Warp?** Enable *Settings → Appearance → Prompt → Shell prompt (PS1)*. Anything off? Run `lyraline doctor`.

<details>
<summary><b>Build from source, installer options, manual setup</b></summary>

<br>

```sh
git clone https://github.com/abhilash-asokan/lyraline.git
cd lyraline
./install.sh
```

What the installer does:

1. Piped from `curl`: downloads the latest release for your OS and CPU and verifies its checksum. From a clone: installs Rust with [rustup](https://rustup.rs) if you don't have it (it asks first) and builds from source.
2. Puts the binary in `~/.local/bin/lyraline`.
3. Adds one hook to your `.zshrc`, `.bashrc` or `config.fish`, between `# >>> lyraline >>>` markers.

Running it again is safe: it updates the binary and replaces its own hook. Options go after `bash -s --` when piping, for example `… | bash -s -- --theme tokyo-neon`.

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

**Updates come to you:** once a day LyraLine checks for a new release, and the next new terminal window offers to install it.

<br>

## ✦ What you get

<table>
<tr>
<td width="33%" valign="top">

### 🫀 A companion
A hi-bit pixel-art mascot who reacts to your work: **happy** after a clean build, **hyped** on a streak, **shocked** by a failure, **sleepy** after midnight.

</td>
<td width="33%" valign="top">

### ⚔️ A game
Every command earns XP. Commits, tests and builds earn more. Chain **combos**, keep **day streaks**, unlock **35 achievements** and finish a **daily quest**.

</td>
<td width="33%" valign="top">

### ⚡ A fast prompt
A single Rust binary. About **4 ms** per prompt, with a strict 15 ms budget for git, so a slow repo never makes you wait.

</td>
</tr>
<tr>
<td width="33%" valign="top">

### 🎨 Eight themes
Each re-skins the prompt, Lyra, the wordmark and comes with its **own painted wallpaper** for your terminal.

</td>
<td width="33%" valign="top">

### 📸 Brag-ready
A **share image** for posting and an auto-updating **stats card** for your GitHub profile.

</td>
<td width="33%" valign="top">

### 🔒 Yours
Your progress stays on your machine. The extras that talk to the network are opt-in, and the update check sends nothing about you.

</td>
</tr>
</table>

<br>

## ✦ Meet Lyra

She takes her colours from your theme, and her face from how your session is going.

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

In the prompt she's a kaomoji. On the splash screen she's real pixel art, drawn fresh at whatever size fits your window: true graphics with a glowing neon wordmark in Ghostty, Kitty, WezTerm and iTerm2, and crisp `▀▄` half-blocks with a hand-drawn pixel wordmark everywhere else.

She dresses for the season (a Santa hat in December, a witch hat in October, sakura in spring, a party hat on your birthday), brings a sidekick (**Byte** the sarcastic cyber-cat, **Pixel** or **Kit**), and plays a tiny animation when you level up or unlock something.

<br>

## ⚔️ Your terminal is an RPG now

<div align="center">
<img src="assets/readme/session.png" width="760" alt="A terminal session: a build extends a 12x combo, failing tests trigger CRITICAL HIT, then fixed tests and a commit trigger LEVEL UP">
</div>

<br>

| | |
|---|---|
| ⚔️ **XP and levels** | +1 for any command that works, +15 a commit, +10 a push or passing tests, +8 a build or deploy. Level *L* takes `25·L·(L−1)` XP: LV10 is a solid week, LV30 a lifestyle. |
| 🔥 **Combos** | Successes in a row: `COMBO!` at 3, `NICE COMBO!` at 5, up to `LEGENDARY!!` at 50. A failure breaks it; Ctrl-C doesn't. Failing tests land a **`CRITICAL HIT!`** |
| 📅 **Day streaks** | Every day with a successful command extends it. From 3 days it shows in the prompt (`7d`), and the first win of each day pays a bonus. |
| ♥ **HP hearts** | ♥♥♥♥♡ shows how your last five commands went. |
| 🏆 **35 achievements** | Bronze ●, silver ◆ and gold ★, six of them secret. *Bug Slayer*, *Night Owl*, *Godlike*, *Commit Legend*, stack ones like *Cloud Deploy* and *Polyglot*… `/achievements` lists them. |
| 🎯 **Daily quest** | One goal a day (*commit 3 times*, *reach a 25x combo*, …) for bonus XP. `/quest` shows your progress. |
| 📊 **Character sheet** | `/stats`: level, clean-run rate, best combo, commits, tests, builds and a 14-day heatmap. `/recap` sums up your week, and turns it into a card with `--png`. |

<details>
<summary><b>The full XP table, combo tiers and extras</b></summary>

<br>

<table>
<tr>
<td valign="top" width="50%">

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

| Streak | Callout |
|---|---|
| 3 | `COMBO!` |
| 5 | `NICE COMBO!` |
| 10 | `UNSTOPPABLE!` |
| 25 | `GODLIKE!` |
| 50 | `LEGENDARY!!` |

</td>
</tr>
</table>

- **More achievements:** *Hello, World* (first commit), *Living Dangerously* (force-push), *Marathon* (a 10-minute command), *On a Roll* (a 7-day streak, then 30 and 100), *Apple Orchard* (an Xcode build), level milestones and the secret ones you'll stumble on.
- **Moods on demand:** `/mood hyped` forces a mood for an hour, `/mood auto` hands control back.
- **Retro chimes** (optional, macOS): a sound when a long command finishes, a fanfare when you level up. `[audio] enabled = true`.
- **Ask Lyra** (opt-in, Claude API): `/lyra why is this slow?`, `/lyra fix` after a failure (the fix lands on your next prompt line for you to run), or `/lyra today` for an end-of-day recap.
- **Bring your own mascot:** `lyraline sprite init robo` copies Lyra's five moods into `~/.config/lyraline/sprites/robo/` as PNGs. Redraw them in any pixel editor (any size; transparent is background; missing moods fall back to `idle.png`), then `lyraline sprite use robo`. `lyraline sprite use lyra` brings her back.
- **Animations:** `lyraline animate all` plays every flourish. Any key skips.

</details>

<br>

## 📸 Show it off

<table>
<tr>
<td width="55%" valign="top">
<img src="assets/readme/share.png" alt="A LyraLine share image: Lyra in the shinobi-dusk theme over a lantern-lit village, with level 12, a 23-day streak, best combo and trophies">
<p align="center"><code>lyraline share</code> · a 1200×630 image of Lyra and your numbers on your theme's wallpaper, made for posting</p>
</td>
<td width="45%" valign="top">
<img src="assets/readme/card.svg" alt="A LyraLine profile card: Lyra, level 12, XP bar, streak, best combo, commits and achievements">
<p align="center"><code>lyraline card --publish</code> · a stats card for your GitHub profile README; <code>[card] auto = true</code> refreshes it daily</p>
</td>
</tr>
</table>

<br>

## 🗡️ Mini-game: Kiko's frost blade

<div align="center">
<img src="assets/readme/blade.png" width="760" alt="Kiko's frost blade: a chibi kunoichi swings her katana in a glowing arc on a snowy path, with snow-capped Mount Fuji, a frozen lake, snowy sakura trees and a red torii behind her">
</div>

<br>

Type **`/blade`** (or `lyraline blade`) for a quick break. Kiko, a kunoichi with a katana, runs along a frozen lake under Mount Fuji, from icy morning through pink twilight to an aurora night.

| Key | |
|---|---|
| <kbd>X</kbd> or <kbd>→</kbd> | Slash: straw dummies (+10), bamboo (+5), ice wisps (+20) and crows (+15) split in two |
| <kbd>C</kbd> | Throw a shuriken at things that fly (ninja scrolls give you more) |
| <kbd>Space</kbd> or <kbd>↑</kbd> | Jump. Stone lanterns can't be cut: *clang* |
| <kbd>↓</kbd> | Duck under crows and wisps |
| <kbd>P</kbd> / <kbd>Esc</kbd> | Pause / quit |

It plays right in your terminal, in a strip under the prompt, and leaves just a one-line score when you quit. It's a casual run: five hearts, a slow build-up in speed, and every 10 hits in a row sets off a sakura storm that gives a heart back. Your best score goes in `lyraline stats`, and every run earns a little XP. Ghostty, Kitty, WezTerm, iTerm2 and Warp show it as crisp pixel art; other terminals (Terminal.app, VS Code, over SSH) get it in half-blocks. macOS and Linux for now.

<br>

## 🎨 Eight themes, eight worlds

Every theme re-skins the prompt, Lyra and the wordmark, and brings its own painted wallpaper. **Miami Vice** is the default. Type **`/theme`** to flip through them with a live preview: arrow keys (or `j`/`k`, or `1`–`9`) move, Enter applies, Esc cancels.

<table>
<tr>
<td width="25%" align="center"><img src="assets/wallpapers/miami-vice.jpg" alt="miami-vice wallpaper: synthwave sunset over a neon city, a grid sea and palm trees"><br><b>miami-vice</b><br><sub>neon sunset over the bay</sub></td>
<td width="25%" align="center"><img src="assets/wallpapers/tokyo-neon.jpg" alt="tokyo-neon wallpaper: night skyline across the water under a full moon, lit towers reflected"><br><b>tokyo-neon</b><br><sub>city lights at full moon</sub></td>
<td width="25%" align="center"><img src="assets/wallpapers/sakura-cyber.jpg" alt="sakura-cyber wallpaper: cherry blossoms framing a snowy peak and a full moon over a lake"><br><b>sakura-cyber</b><br><sub>cherry blossoms and a snowy peak</sub></td>
<td width="25%" align="center"><img src="assets/wallpapers/mecha-hud.jpg" alt="mecha-hud wallpaper: view from a spaceship cockpit, holographic HUD over a planet at night"><br><b>mecha-hud</b><br><sub>cockpit HUD over a planet</sub></td>
</tr>
<tr>
<td width="25%" align="center"><img src="assets/wallpapers/gameboy-pocket.jpg" alt="gameboy-pocket wallpaper: green pixel-art lake among mountains at sunset, with a jetty"><br><b>gameboy-pocket</b><br><sub>four-shade pixel lake</sub></td>
<td width="25%" align="center"><img src="assets/wallpapers/shinobi-dusk.jpg" alt="shinobi-dusk wallpaper: hillside village of tiled roofs, lanterns and bridges under a huge moon"><br><b>shinobi-dusk</b><br><sub>village of lanterns at moonrise</sub></td>
<td width="25%" align="center"><img src="assets/wallpapers/spirit-forest.jpg" alt="spirit-forest wallpaper: sunbeams through a misty pine forest, fireflies along a path"><br><b>spirit-forest</b><br><sub>sunbeams through a misty forest</sub></td>
<td width="25%" align="center"><img src="assets/wallpapers/magical-starlight.jpg" alt="magical-starlight wallpaper: fairy-tale castle on pink clouds under a crescent moon and shooting stars"><br><b>magical-starlight</b><br><sub>a castle in the clouds</sub></td>
</tr>
</table>

<details>
<summary><b>See each theme in the terminal</b></summary>

<br>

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

</details>

```sh
lyraline theme list              # swatches for every theme
lyraline theme show tokyo-neon   # preview before you commit
lyraline theme set tokyo-neon
lyraline theme new mine --primary "#ff3ea5" --secondary "#00e5ff" --accent "#ffd319"
```

`theme new` derives the rest of the palette, and Lyra's colours, from two or three of yours; themes you make get a wallpaper scene drawn in their colours. Or copy any file from [`themes/`](themes) to `~/.config/lyraline/themes/<name>.toml` and change the hex codes. Optional keys (`hair`, `hair2`, `eyes`, `skin`, `mouth`, `blush`, `clothes`, `warm`) recolour Lyra herself.

<br>

## 🖥️ Your terminal, dressed to match

`lyraline setup-terminal <terminal> --write` writes a config for your terminal app that matches your theme, with its wallpaper behind your text and a little extra line spacing. After that, switching theme swaps the colours and the wallpaper too (`[terminal] sync = false` to stop that).

| Terminal | Background | Graphics |
|---|---|---|
| **Ghostty** | **animated**: a shader draws a synthwave sunset live (twinkling stars, scrolling sun stripes, a flowing grid), only behind the text. Or the theme's wallpaper. | Kitty protocol |
| **Kitty** | wallpaper, tinted | Kitty protocol |
| **WezTerm** | wallpaper, dimmed | Kitty protocol |
| **iTerm2** | wallpaper, blended (Dynamic Profile, loads automatically) | OSC 1337 |
| **Warp** | wallpaper in a custom theme (restart Warp after switching) | half-blocks |
| VS Code, Terminal.app, tmux, SSH | theme colours; the prompt just works | half-blocks |

```sh
lyraline setup-terminal ghostty           # print it
lyraline setup-terminal ghostty --write   # write it (plus wallpaper and shader) and show how to include it
lyraline background --out wall.png        # just the wallpaper, any size
```

<br>

## ⚡ Fast, honestly measured

| | per prompt |
|---|---|
| outside a git repo | **~4 ms** (about 2 ms of that is the OS starting the process) |
| inside a git repo | **~11 ms** (mostly `git status`) |
| a huge or slow repo | **never more than the 15 ms budget** |

<sub>Measured on an M2 Pro, including process start.</sub>

- The branch name is read straight from `.git/HEAD`, with no subprocess.
- `git status` runs on its own thread. If it misses the budget, the prompt shows the last cached status (marked ⏳) and a background refresh warms the cache for next time.
- Stack detection (Swift, Node, Python, Rust, Go, Docker, your Salesforce org alias, and AI agents like Claude Code) is pure file and environment checks.

<br>

## ⚙️ Make it yours

Everything lives in `~/.config/lyraline/config.toml`, and every key is optional. `/config` opens it in your editor.

<details>
<summary><b>The full config file</b></summary>

<br>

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

</details>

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
| `/doctor` or `lyraline doctor` | Check the hook, font, terminal, speed and config, and say how to fix what's off |
| `/reload` | Reload LyraLine in this shell after an update |
| `lyraline setup [--shell zsh\|bash\|fish\|powershell] [--undo]` | Add the shell hook (after `brew install`), or remove it |
| `/blade` or `lyraline blade` | Kiko's frost blade, a ninja runner mini-game (Esc quits) |
| `lyraline update [--check]` | Update to the latest release, the way you installed it (Homebrew, install script or Windows) |
| `lyraline recap [--png FILE]` | Your week, in the terminal or as a card |
| `lyraline card [--out FILE] [--publish [--repo owner/name]]` | SVG stats card for your GitHub profile |
| `lyraline share [--out FILE]` | A 1200×630 image of Lyra and your stats on the theme's wallpaper, made for posting |
| `lyraline sprite [list \| init <name> \| use <name>]` | Custom mascot sprite packs |
| `lyraline animate [levelup\|achievement\|quest\|star\|walk\|wave\|eq\|all]` | Play the animations |
| `lyraline theme new <name> --primary C --secondary C [--accent C]` | Generate a theme from your colours |
| `lyraline theme list \| show <name> \| set <name>` | Browse and switch themes from scripts |
| `lyraline splash [--mood hyped]` | Show the startup screen |
| `lyraline mascot [--size 32]` | Preview all five moods in your terminal |
| `lyraline mascot --export ./art` | Save each mood as a PNG, plus an animated GIF |
| `lyraline stats` | Your character sheet |
| `lyraline background [--out FILE] [--size 2560x1600]` | Write the theme's wallpaper |
| `lyraline setup-terminal <ghostty\|kitty\|wezterm\|iterm2\|warp> [--write]` | Matching terminal config |
| `lyraline init <zsh\|bash\|fish\|powershell>` | Print the shell hook |

Environment variables: `LYRALINE_THEME` overrides the theme for one shell. `LYRALINE_GRAPHICS=kitty|iterm|halfblock` forces a graphics mode. `LYRALINE_NO_SPLASH=1` skips the splash. `LYRALINE_NO_ANIM=1` turns off animations. `LYRALINE_NO_UPDATE_CHECK=1` turns off the update check. [`NO_COLOR`](https://no-color.org) turns off colours (the splash falls back to text, and heatmaps to ░▒▓█).

</details>

<br>

## 💬 FAQ

<details><summary><b>Will this slow down my shell?</b></summary><br>No. The prompt costs a few milliseconds, and git is capped at 15 ms with a cached fallback. The splash runs once, when a shell opens. Turn it off with <code>[splash] enabled = false</code>.</details>

<details><summary><b>Does it track me or send anything anywhere?</b></summary><br>No. Your XP, achievements and quests live in <code>~/.local/share/lyraline/state.json</code> on your machine. Once a day LyraLine asks GitHub for the latest release version (one request, nothing about you sent; <code>[update] check = false</code> or <code>LYRALINE_NO_UPDATE_CHECK=1</code> turns it off). Two other things talk to the network, and both are off until you turn them on. <code>lyraline card --publish</code> (or <code>[card] auto</code>) commits your stats card to a GitHub repo of yours through the GitHub CLI. <code>/lyra</code> is off until you set <code>[ai] enabled = true</code>; it then sends your question, anything you pipe into it, and your last command and its exit code to the Claude API, using <code>ANTHROPIC_API_KEY</code> or your <code>ant auth login</code> session.</details>

<details><summary><b>How do I update?</b></summary><br>LyraLine checks for a new release once a day. When there is one, the next new terminal window asks <i>Update now? [Y/n/s]</i>: Enter updates, <code>n</code> asks again tomorrow, <code>s</code> skips that version. Or run <code>lyraline update</code> any time. It uses whatever you installed with: <code>brew upgrade</code> for Homebrew, the install script for the curl one-liner, <code>install.ps1</code> on Windows. Built from source? <code>git pull && ./install.sh</code>.</details>

<details><summary><b>Something looks wrong.</b></summary><br>Run <code>lyraline doctor</code>. It checks the shell hook, conflicting prompt themes, your font, terminal, prompt speed and config, and prints the fix for anything that's off.</details>

<details><summary><b>Can I cheat by running <code>ls</code> 500 times?</b></summary><br>Technically, yes. Lyra will know, though. Commits, tests and builds are worth 10–15× more anyway.</details>

<details><summary><b>How do I uninstall?</b></summary><br><code>./install.sh --uninstall</code> (or <code>curl -fsSL https://raw.githubusercontent.com/abhilash-asokan/lyraline/main/install.sh | bash -s -- --uninstall</code>) removes the binary and the shell hook. Homebrew: <code>lyraline setup --undo</code>, then <code>brew uninstall lyraline</code>. Your config and XP stay. Delete <code>~/.config/lyraline</code> and <code>~/.local/share/lyraline</code> for a clean slate.</details>

<br>

## 🗺️ Roadmap

- [x] Powerline prompt, splash screen, XP, combos and moods
- [x] Eight themes with painted wallpapers, plus custom themes
- [x] Hi-bit mascot, neon wordmark and an animated Ghostty background
- [x] Terminal configs for Ghostty, Kitty, WezTerm, iTerm2 and Warp
- [x] Achievements, daily quests, day streaks, weekly recaps and sidekicks
- [x] Seasonal outfits and in-terminal animations
- [x] `/lyra`: ask your mascot (Claude API, opt-in)
- [x] Bring your own sprite (PNG packs for custom mascots)
- [x] Prebuilt binaries, a one-line installer, a Homebrew tap and in-shell updates
- [x] PowerShell and Windows (beta)
- [x] Kiko's frost blade, a ninja runner mini-game

Ideas and bug reports welcome: [open an issue](https://github.com/abhilash-asokan/lyraline/issues/new/choose).

<br>

## 🛠️ Contributing

```sh
cargo test                     # unit tests
cargo run -- mascot --size 32  # see your changes
scripts/readme-art/gen.sh      # regenerate every README screenshot from real output
```

> [!NOTE]
> **Human contributors only.** AI tools are welcome as helpers, but never as credited authors. `./install.sh` turns on a git hook that strips AI co-author lines and rejects AI author identities, and CI checks every commit. Rules for AI agents are in [`AGENTS.md`](AGENTS.md).

The screenshots in this README are real LyraLine output, rendered by `scripts/readme-art/gen.sh`; if you change how something looks, regenerate them. The wallpapers are painted images in [`assets/wallpapers/`](assets/wallpapers).

The neon wordmark is traced from [Yellowtail](https://fonts.google.com/specimen/Yellowtail) (Apache 2.0) and [Michroma](https://fonts.google.com/specimen/Michroma) (OFL 1.1) by `scripts/logo/render-logo.mjs`.

<br>

<div align="center">

<img src="assets/readme/mascot/miami-vice/happy.png" width="56"><br>
<sub>MIT licensed · made with ♥ and a lot of non-zero exit codes</sub>

</div>
