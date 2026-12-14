# Instructions for AI coding agents

This applies to every AI assistant working in this repository: Claude Code, Codex, Cursor, Copilot, Gemini, Aider, Devin and others.

## No AI attribution, ever

- Never add `Co-authored-by:` trailers for an AI agent or AI company to commit messages.
- Never add "Generated with …" or "🤖" attribution lines to commits, PR titles or PR descriptions.
- Never commit with an AI identity as author or committer, such as `noreply@anthropic.com` or a `*[bot]` address. Use the repository's configured git identity as it is.
- Never change the git identity (`git config user.*`), globally or locally.

AI agents must never appear as contributors to this project. Three layers enforce this:

1. `.githooks/commit-msg` strips AI co-author lines and rejects AI author identities.
2. `.claude/settings.json` turns off Claude Code's own attribution.
3. CI runs `scripts/check-no-ai-attribution.sh` and fails on any offending commit.

Don't weaken, bypass (`--no-verify`) or remove any of these.

## Project basics

- Rust CLI: `cargo test` must pass before committing.
- Run `scripts/readme-art/gen.sh` after visual changes, so the README images stay real output.
- Run `./install.sh` once after cloning. It also turns on the git hook for this repo.
