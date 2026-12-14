#!/usr/bin/env bash
# LyraLine installer.
#
# Without cloning (downloads a prebuilt binary, no Rust needed):
#   curl -fsSL https://raw.githubusercontent.com/abhilash-asokan/lyraline/main/install.sh | bash
#   curl -fsSL …/install.sh | bash -s -- --theme tokyo-neon
#
# From a clone (builds from source):
#   ./install.sh                  build, install, hook into your shell
#   ./install.sh --prebuilt       download the release binary instead of building
#   ./install.sh --version v0.3.0 a specific release (implies --prebuilt)
#   ./install.sh --theme tokyo-neon
#   ./install.sh --shell bash     hook a different shell than $SHELL
#   ./install.sh --with-font      also install Terminess Nerd Font (macOS/Homebrew)
#   ./install.sh --no-hook        install the binary only
#   ./install.sh --yes            don't ask before installing Rust
#   ./install.sh --uninstall      remove the binary and the shell hook
#
# Env: LYRALINE_PREFIX (default ~/.local) — the binary goes in $LYRALINE_PREFIX/bin.

set -euo pipefail

# Piped into bash there is no script file, hence no source tree to build.
REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]:-.}")" && pwd)"
GH_REPO="abhilash-asokan/lyraline"
PREFIX="${LYRALINE_PREFIX:-$HOME/.local}"
BIN_DIR="$PREFIX/bin"
BIN="$BIN_DIR/lyraline"
MARK_BEGIN="# >>> lyraline >>>"
MARK_END="# <<< lyraline <<<"

shell_name="$(basename "${SHELL:-zsh}")"
theme=""
with_font=0
hook=1
assume_yes=0
uninstall=0
prebuilt=0
release="latest"

pink=$'\033[38;2;255;121;198m'; cyan=$'\033[38;2;139;233;253m'; mint=$'\033[38;2;80;250;123m'
yellow=$'\033[38;2;241;250;140m'; red=$'\033[38;2;255;85;85m'; dim=$'\033[2m'; bold=$'\033[1m'; reset=$'\033[0m'

say()  { printf '%s\n' "${pink}${bold}▸${reset} $*"; }
ok()   { printf '%s\n' "  ${mint}✓${reset} $*"; }
warn() { printf '%s\n' "  ${yellow}!${reset} $*"; }
die()  { printf '%s\n' "${red}✗ $*${reset}" >&2; exit 1; }
usage() {
  cat <<'EOF'
LyraLine installer

  install.sh [options]          from a clone: build from source; piped: download a release

  --prebuilt         download the release binary instead of building (no Rust needed)
  --version TAG      install a specific release, e.g. v0.3.0 (implies --prebuilt)
  --theme NAME       set the theme (lyraline theme list)
  --shell SHELL      hook zsh, bash or fish instead of your login shell
  --with-font        also install Terminess Nerd Font (macOS + Homebrew)
  --no-hook          install the binary only
  --yes              don't ask before installing Rust
  --uninstall        remove the binary and the shell hook (your XP is kept)

Env: LYRALINE_PREFIX (default ~/.local): the binary goes in $LYRALINE_PREFIX/bin.
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --theme)     theme="${2:?--theme needs a name}"; shift 2 ;;
    --shell)     shell_name="${2:?--shell needs zsh|bash|fish}"; shift 2 ;;
    --with-font) with_font=1; shift ;;
    --no-hook)   hook=0; shift ;;
    -y|--yes)    assume_yes=1; shift ;;
    --uninstall) uninstall=1; shift ;;
    --prebuilt)  prebuilt=1; shift ;;
    --version)   release="${2:?--version needs a tag like v0.3.0}"; prebuilt=1; shift 2 ;;
    -h|--help)   usage; exit 0 ;;
    *) die "unknown option: $1 (try --help)" ;;
  esac
done

# Build from source only inside a LyraLine source tree.
if [[ $prebuilt -eq 0 ]] && ! grep -qs '^name = "lyraline"' "$REPO_DIR/Cargo.toml"; then
  prebuilt=1
fi

case "$shell_name" in
  zsh)  rc="${ZDOTDIR:-$HOME}/.zshrc";             line="eval \"\$('$BIN' init zsh)\"" ;;
  bash) rc="$HOME/.bashrc";                        line="eval \"\$('$BIN' init bash)\"" ;;
  fish) rc="${XDG_CONFIG_HOME:-$HOME/.config}/fish/config.fish"; line="'$BIN' init fish | source" ;;
  *) die "unsupported shell '$shell_name' (zsh, bash or fish; pick one with --shell)" ;;
esac

# Remove our marked block from a file, leaving everything else untouched.
strip_block() {
  local f="$1"
  [[ -f "$f" ]] || return 0
  grep -qF "$MARK_BEGIN" "$f" || return 0
  local tmp; tmp="$(mktemp)"
  # Blank lines are held back so the one we put before our block goes with it.
  awk -v b="$MARK_BEGIN" -v e="$MARK_END" '
    $0 == b { skip = 1; blanks = 0; next }
    $0 == e { skip = 0; next }
    skip    { next }
    /^$/    { blanks++; next }
            { while (blanks > 0) { print ""; blanks-- } print }
    END     { while (blanks > 0) { print ""; blanks-- } }' "$f" > "$tmp"
  cat "$tmp" > "$f"   # keep the original file's permissions / symlink
  rm -f "$tmp"
}

# ── uninstall ────────────────────────────────────────────────────────────────
if [[ $uninstall -eq 1 ]]; then
  say "Uninstalling LyraLine"
  for f in "${ZDOTDIR:-$HOME}/.zshrc" "$HOME/.bashrc" "$HOME/.bash_profile" \
           "${XDG_CONFIG_HOME:-$HOME/.config}/fish/config.fish"; do
    if [[ -f "$f" ]] && grep -qF "$MARK_BEGIN" "$f"; then
      strip_block "$f"; ok "removed hook from $f"
    fi
  done
  if [[ -f "$BIN" ]]; then rm -f "$BIN"; ok "removed $BIN"; fi
  printf '%s\n' "  ${dim}Your XP and config are kept in ~/.local/share/lyraline and ~/.config/lyraline.${reset}"
  printf '%s\n' "  ${dim}Delete those folders too if you want a clean slate.${reset}"
  exit 0
fi

printf '\n%s\n\n' "  ${pink}${bold}LYRA${cyan}//${pink}LINE${reset} ${dim}installer${reset}"

if [[ $prebuilt -eq 1 ]]; then
# ── 1–2. Download a prebuilt binary ─────────────────────────────────────────
case "$(uname -s)-$(uname -m)" in
  Darwin-arm64)                target="aarch64-apple-darwin" ;;
  Darwin-x86_64)               target="x86_64-apple-darwin" ;;
  Linux-x86_64)                target="x86_64-unknown-linux-musl" ;;
  Linux-aarch64|Linux-arm64)   target="aarch64-unknown-linux-musl" ;;
  *) die "no prebuilt binary for $(uname -s) $(uname -m). Clone the repo and run ./install.sh to build from source." ;;
esac
command -v curl >/dev/null 2>&1 || die "curl is needed to download LyraLine."
if [[ "$release" == latest ]]; then
  base="https://github.com/$GH_REPO/releases/latest/download"
else
  base="https://github.com/$GH_REPO/releases/download/$release"
fi
asset="lyraline-$target.tar.gz"
say "Downloading $asset ($release)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
curl -fsSL --proto '=https' --tlsv1.2 -o "$work/$asset" "$base/$asset" \
  || die "download failed: $base/$asset"
curl -fsSL --proto '=https' --tlsv1.2 -o "$work/$asset.sha256" "$base/$asset.sha256" \
  || die "download failed: $base/$asset.sha256"
want="$(awk '{print $1}' "$work/$asset.sha256")"
if command -v shasum >/dev/null 2>&1; then
  got="$(shasum -a 256 "$work/$asset" | awk '{print $1}')"
else
  got="$(sha256sum "$work/$asset" | awk '{print $1}')"
fi
[[ -n "$want" && "$want" == "$got" ]] || die "checksum mismatch for $asset (expected $want, got $got)."
ok "checksum verified"
tar -xzf "$work/$asset" -C "$work" lyraline || die "couldn't unpack $asset"
built="$work/lyraline"
else
# ── 1. Rust toolchain ───────────────────────────────────────────────────────
say "Checking for Rust"
for d in "$HOME/.cargo/bin" /opt/homebrew/opt/rustup/bin /usr/local/opt/rustup/bin; do
  [[ -x "$d/cargo" ]] && PATH="$d:$PATH"
done
# Ask before downloading anything; --yes skips the question.
confirm_download() {
  [[ $assume_yes -eq 1 ]] && return 0
  if [[ -t 0 ]]; then
    read -r -p "  $1 [Y/n] " ans
    [[ -z "$ans" || "$ans" =~ ^[Yy] ]] || die "Rust is required. Install it from https://rustup.rs and re-run."
  else
    die "Rust is required. Re-run with --yes to install it, or install from https://rustup.rs."
  fi
}
# A rustup proxy can exist without any toolchain behind it, so run it, don't just find it.
rust_works() { RUSTUP_AUTO_INSTALL=0 cargo --version >/dev/null 2>&1; }

if rust_works; then
  ok "$(cargo --version)"
elif command -v rustup >/dev/null 2>&1; then
  warn "rustup is installed, but no Rust toolchain is set up yet."
  confirm_download "Install the stable toolchain now (~200 MB)?"
  rustup toolchain install stable --profile minimal
  rustup default stable >/dev/null
  rust_works || die "rustup finished but cargo still doesn't run."
  ok "$(cargo --version)"
else
  warn "Rust (cargo) is not installed."
  confirm_download "Install it now with rustup (https://rustup.rs, ~200 MB)?"
  command -v curl >/dev/null 2>&1 || die "curl is needed to install Rust."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --no-modify-path
  PATH="$HOME/.cargo/bin:$PATH"
  rust_works || die "rustup finished but cargo doesn't run."
  ok "$(cargo --version)"
fi

# ── 2. Build ────────────────────────────────────────────────────────────────
say "Building (release)"
( cd "$REPO_DIR" && cargo build --release --locked --quiet ) || die "build failed — see the errors above."
ok "built target/release/lyraline"

# In a git clone, turn on the repo's hooks (keeps AI attribution out of commits).
if git -C "$REPO_DIR" rev-parse --git-dir >/dev/null 2>&1 && [[ -d "$REPO_DIR/.githooks" ]]; then
  git -C "$REPO_DIR" config core.hooksPath .githooks && ok "enabled repo git hooks (.githooks)"
fi
built="$REPO_DIR/target/release/lyraline"
fi

# ── 3. Install the binary ───────────────────────────────────────────────────
say "Installing to $BIN_DIR"
mkdir -p "$BIN_DIR"
# Copy to a temp name and rename, so a running shell never sees a half-written binary.
cp "$built" "$BIN.new"
chmod 755 "$BIN.new"
mv -f "$BIN.new" "$BIN"
ok "$("$BIN" --version)"
case ":$PATH:" in
  *":$BIN_DIR:"*) ;;
  *) warn "$BIN_DIR isn't on your PATH. The shell hook uses the full path, so the prompt works anyway."
     warn "To run 'lyraline' by name, add:  export PATH=\"$BIN_DIR:\$PATH\"" ;;
esac

# ── 4. Theme ────────────────────────────────────────────────────────────────
if [[ -n "$theme" ]]; then
  "$BIN" theme set "$theme" >/dev/null || die "unknown theme '$theme' — see: $BIN theme list"
  ok "theme set to $theme"
fi

# ── 5. Shell hook ───────────────────────────────────────────────────────────
if [[ $hook -eq 1 ]]; then
  say "Hooking into $shell_name ($rc)"
  mkdir -p "$(dirname "$rc")"
  touch "$rc"
  strip_block "$rc"   # re-running replaces the old block instead of duplicating it
  {
    printf '\n%s\n' "$MARK_BEGIN"
    printf '%s\n' "# Added by LyraLine's install.sh. Remove with: install.sh --uninstall"
    printf '%s\n' "$line"
    printf '%s\n' "$MARK_END"
  } >> "$rc"
  ok "added hook (wrapped in '$MARK_BEGIN' markers)"

  # macOS bash login shells read ~/.bash_profile, not ~/.bashrc.
  if [[ "$shell_name" == bash && "$(uname)" == Darwin ]] && ! grep -qs 'bashrc' "$HOME/.bash_profile"; then
    warn "macOS bash reads ~/.bash_profile. Make sure it sources ~/.bashrc."
  fi
  # Other prompt themes fight over PROMPT/PS1.
  # Only live config counts: skip commented-out lines and trailing comments.
  if sed -e '/^[[:space:]]*#/d' -e 's/[[:space:]]#.*$//' "$rc" 2>/dev/null \
       | grep -qE 'powerlevel10k|starship init|oh-my-posh|ZSH_THEME="[^"]+"'; then
    warn "Found another prompt theme in $rc (p10k / starship / oh-my-posh / ZSH_THEME)."
    warn "Disable it (e.g. ZSH_THEME=\"\") so LyraLine's prompt isn't overwritten."
  fi
fi

# ── 6. Font ─────────────────────────────────────────────────────────────────
if [[ $with_font -eq 1 ]]; then
  say "Installing Terminess Nerd Font"
  if [[ "$(uname)" == Darwin ]] && command -v brew >/dev/null 2>&1; then
    brew install --cask font-terminess-ttf-nerd-font && ok "installed — select it in your terminal's settings"
  else
    warn "Automatic font install needs macOS + Homebrew. Grab it from https://www.nerdfonts.com/font-downloads"
  fi
elif ! { ls "$HOME/Library/Fonts" /Library/Fonts "$HOME/.local/share/fonts" /usr/share/fonts 2>/dev/null || true; } \
       | grep -qiE 'nerd|NF[-. ]'; then   # missing font dirs must not fail the pipe
  warn "No Nerd Font found. Icons need one: re-run with --with-font, or set icons = \"plain\" in ~/.config/lyraline/config.toml"
fi

# ── done ────────────────────────────────────────────────────────────────────
printf '\n%s\n' "  ${mint}${bold}Done!${reset} Open a new terminal tab, or run:  ${cyan}exec $shell_name${reset}"
printf '%s\n'   "  ${dim}Try: lyraline mascot · lyraline theme list · lyraline setup-terminal ghostty${reset}"
if [[ "${TERM_PROGRAM:-}" == "WarpTerminal" ]]; then
  printf '%s\n' "  ${yellow}Warp:${reset} enable Settings → Appearance → Prompt → ${bold}Shell prompt (PS1)${reset}"
fi
echo
