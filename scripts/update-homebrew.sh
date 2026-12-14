#!/usr/bin/env bash
# Point the Homebrew tap at a published release.
#   scripts/update-homebrew.sh v0.3.0          write, commit and push the formula
#   scripts/update-homebrew.sh v0.3.0 --print  just print it
#
# The tap lives in github.com/abhilash-asokan/homebrew-lyraline, so users run
#   brew tap abhilash-asokan/lyraline && brew trust abhilash-asokan/lyraline && brew install lyraline
# Commits use this repo's git identity (git -c, nothing is reconfigured).
set -euo pipefail

TAG="${1:?usage: update-homebrew.sh vX.Y.Z [--print]}"
MODE="${2:-}"
REPO="abhilash-asokan/lyraline"
TAP="abhilash-asokan/homebrew-lyraline"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION="${TAG#v}"
BASE="https://github.com/$REPO/releases/download/$TAG"

sha() { # target -> sha256 of its release archive
  curl -fsSL "$BASE/lyraline-$1.tar.gz.sha256" | awk '{print $1}'
}

formula() {
  cat <<EOF
class Lyraline < Formula
  desc "Anime/cyber Powerline prompt, splash screen and RPG HUD for your terminal"
  homepage "https://github.com/$REPO"
  license "MIT"

  on_macos do
    on_arm do
      url "$BASE/lyraline-aarch64-apple-darwin.tar.gz"
      sha256 "$(sha aarch64-apple-darwin)"
    end
    on_intel do
      url "$BASE/lyraline-x86_64-apple-darwin.tar.gz"
      sha256 "$(sha x86_64-apple-darwin)"
    end
  end

  on_linux do
    on_arm do
      url "$BASE/lyraline-aarch64-unknown-linux-musl.tar.gz"
      sha256 "$(sha aarch64-unknown-linux-musl)"
    end
    on_intel do
      url "$BASE/lyraline-x86_64-unknown-linux-musl.tar.gz"
      sha256 "$(sha x86_64-unknown-linux-musl)"
    end
  end

  def install
    bin.install "lyraline"
  end

  def caveats
    <<~EOS
      Hook LyraLine into your shell, then open a new tab:
        zsh:   echo 'eval "\$(lyraline init zsh)"' >> ~/.zshrc
        bash:  echo 'eval "\$(lyraline init bash)"' >> ~/.bashrc
        fish:  echo 'lyraline init fish | source' >> ~/.config/fish/config.fish
      Turn off other prompt themes (powerlevel10k, starship) first.
      For the icons, use a Nerd Font, or set icons = "plain" in ~/.config/lyraline/config.toml.
    EOS
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/lyraline --version")
    assert_match "lyraline", shell_output("#{bin}/lyraline init zsh")
  end
end
EOF
}

text="$(formula)"
if [[ "$MODE" == --print ]]; then printf '%s\n' "$text"; exit 0; fi

email="$(git -C "$ROOT" config user.email)"
name="$(git -C "$ROOT" config user.name)"
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
gh repo clone "$TAP" "$work/tap" -- --quiet
mkdir -p "$work/tap/Formula"
printf '%s\n' "$text" > "$work/tap/Formula/lyraline.rb"
cd "$work/tap"
git add Formula/lyraline.rb
if git diff --cached --quiet; then echo "formula already at $TAG"; exit 0; fi
git -c user.email="$email" -c user.name="$name" commit -qm "lyraline $VERSION"
git push -q origin HEAD
echo "tap updated: brew install abhilash-asokan/lyraline/lyraline ($VERSION)"
