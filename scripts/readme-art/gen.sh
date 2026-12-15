#!/usr/bin/env bash
# Regenerate every image in assets/readme/ from real LyraLine output.
#   scripts/readme-art/gen.sh
# Needs: cargo, node with Playwright (NODE_PATH pointing at it), Google Chrome,
# and the MesloLGS NF font. Uses a throwaway state dir: your own XP is untouched.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
ART="$ROOT/assets/readme"
HERE="$ROOT/scripts/readme-art"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

export NODE_PATH="${NODE_PATH:-$(npm root -g)}"
export XDG_DATA_HOME="$WORK/data" XDG_CONFIG_HOME="$WORK/cfg" XDG_CACHE_HOME="$WORK/cache"
export USER=senpai LYRALINE_GRAPHICS=halfblock LYRALINE_NO_ANIM=1
unset LYRALINE_THEME
# No seasonal outfits: the README art should look the same all year.
mkdir -p "$XDG_CONFIG_HOME/lyraline"
printf '[mascot]\nseasonal = false\n' > "$XDG_CONFIG_HOME/lyraline/config.toml"

(cd "$ROOT" && cargo build --release --quiet)
B="$ROOT/target/release/lyraline"
DIM=$'\033[2m'; RST=$'\033[0m'; WHITE=$'\033[38;2;248;248;242m'

# A tidy demo repo so the git segment shows a realistic state.
DEMO="$WORK/lyraline"
mkdir -p "$DEMO/src" && cd "$DEMO"
git init -q -b main && git config user.email demo@example.com && git config user.name demo
printf '[package]\nname = "demo"\n' > Cargo.toml && echo 'fn main() {}' > src/main.rs
git add -A && git commit -qm init
echo '// combo math' >> src/main.rs && echo 'x' > src/rpg.rs && git add src/rpg.rs
SPLASH_DIR="$WORK/home" && mkdir -p "$SPLASH_DIR"

# state.json with a lived-in character sheet.
write_state() { # xp combo best commands
  mkdir -p "$XDG_DATA_HOME/lyraline"
  local today; today=$(date +%s)
  local days="" counts=(34 51 12 0 67 88 45)
  for i in 6 5 4 3 2 1 0; do
    local d; d=$(date -r $((today - i * 86400)) +%Y-%m-%d)
    days+="\"$d\":{\"cmds\":${counts[$((6 - i))]},\"xp\":$((counts[$((6 - i))] * 2)),\"commits\":3,\"fails\":2},"
  done
  cat > "$XDG_DATA_HOME/lyraline/state.json" <<EOF
{"xp":$1,"commands":$4,"successes":$(($4 - 180)),"failures":180,"combo":$2,"best_combo":$3,
 "commits":312,"pushes":140,"tests":655,"builds":402,"last_status":0,"last_at":$today,"last_kind":"commit",
 "recent":[true,true,true,true,true],"daily":{${days%,}},
 "streak":23,"best_streak":41,"streak_day":"$(date -r "$today" +%Y-%m-%d)"}
EOF
}
type_cmd() { printf '%s%s%s\n' "$WHITE" "$1" "$RST"; }
out() { printf '%s%s%s\n' "$DIM" "$1" "$RST"; }
P() { (cd "$DEMO" && "$B" prompt --shell plain "$@"); }

# ── hero: splash + prompt ──────────────────────────────────────────────────
write_state 3750 12 40 2847
{
  (cd "$SPLASH_DIR" && COLUMNS=112 "$B" splash --mood hyped)
  echo
  P --ran --status 0 --cmd "cargo build --release" --duration-ms 4210; type_cmd "git push"
} > "$WORK/hero.ansi"
VOID="#0E0A1F"
node "$HERE/render.mjs" "$ART/hero.png" "lyraline — zsh — 112×32" "$WORK/hero.ansi" 112 "$VOID"

# ── session story: combo → critical hit → recovery → level up ─────────────
write_state 3866 11 40 2847
{
  P; type_cmd "cargo build --release"; out "    Finished \`release\` profile [optimized] in 4.21s"; echo
  P --ran --status 0 --cmd "cargo build --release" --duration-ms 4210; type_cmd "cargo test"
  out "test result: FAILED. 25 passed; 1 failed"; echo
  P --ran --status 101 --cmd "cargo test" --duration-ms 1830; type_cmd "nvim src/rpg.rs"; echo
  P --ran --status 0 --cmd "nvim src/rpg.rs"; type_cmd "cargo test"; out "test result: ok. 26 passed; 0 failed"; echo
  P --ran --status 0 --cmd "cargo test" --duration-ms 2310; type_cmd "git commit -m 'fix combo math'"
  out "[main 3f2a1c9] fix combo math"; echo
  P --ran --status 0 --cmd "git commit -m x"
} > "$WORK/session.ansi"
node "$HERE/render.mjs" "$ART/session.png" "a typical tuesday" "$WORK/session.ansi" 72 "$VOID"

# ── themes ─────────────────────────────────────────────────────────────────
write_state 3750 7 40 2847
for t in miami-vice sakura-cyber tokyo-neon mecha-hud gameboy-pocket shinobi-dusk spirit-forest magical-starlight; do
  bg=$(grep '^void' "$ROOT/themes/$t.toml" | grep -o '#[0-9A-Fa-f]*')
  (cd "$DEMO" && COLUMNS=74 "$B" theme show "$t") > "$WORK/$t.ansi"
  node "$HERE/render.mjs" "$ART/theme-$t.png" "$t" "$WORK/$t.ansi" 74 "$bg"
  LYRALINE_THEME=$t "$B" mascot --export "$ART/mascot/$t" >/dev/null
done

# Wallpapers are painted images in assets/wallpapers/; the README uses them as is.

# ── Kiko's frost blade: one demo frame of the mini-game ─────────────────────
"$B" blade --frame "$ART/blade.png" --width 1200

# ── show it off: the share image and the GitHub profile card ───────────────
write_state 3750 7 40 2847
# A few unlocked achievements, so the trophy row isn't empty.
sed -i '' -e '$ s/}$/,"achievements":{"hello-world":1,"first-push":1,"bug-slayer":1,"night-owl":1,"combo-25":1,"centurion":1,"streak-7":1,"escape-artist":1,"marathon":1,"polyglot":1,"level-10":1,"streak-30":1}}/' "$XDG_DATA_HOME/lyraline/state.json"
LYRALINE_THEME=shinobi-dusk "$B" share --out "$ART/share.png" >/dev/null
"$B" card --out "$ART/card.svg" >/dev/null

echo "done → $ART"
