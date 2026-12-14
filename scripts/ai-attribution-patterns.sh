# Shared by .githooks/commit-msg and scripts/check-no-ai-attribution.sh.
# Case-insensitive extended regexes.

# Names or emails of AI agents and AI companies.
AI_IDENTITY_RE='(claude|anthropic|copilot|openai|chatgpt|codex|gemini|cursor[ -]?agent|@cursor\.(com|sh)|devin|aider|windsurf|codeium|tabnine|sweep-?ai|codewhisperer|amazon q|\[bot\]@)'

# Lines that credit an AI in a commit message.
AI_TRAILER_RE="^[[:space:]]*(co-authored-by|signed-off-by|assisted-by|generated-by):.*${AI_IDENTITY_RE}"
AI_BANNER_RE='(generated (with|by) .*(claude|copilot|cursor|codex|gemini|chatgpt|ai\b)|^[[:space:]]*🤖)'
