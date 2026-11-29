// Settings for Phase 1. Phase 2 moves these into a settings window.
// `pub` = other files can use it. `const` = a fixed value.

pub const HOTKEY: &str = "ctrl+alt+space";
pub const MODEL: &str = "gemini-3.5-flash-lite";
pub const THINKING_LEVEL: &str = "LOW"; // MINIMAL, LOW, MEDIUM, HIGH, or "" for default
pub const MAX_OUTPUT_TOKENS: u32 = 4096; // thinking counts toward this too
pub const MAX_INPUT_CHARS: usize = 8000;
pub const TIMEOUT_SECS: u64 = 60;

pub const SYSTEM_PROMPT: &str = "You answer questions that the user has selected on their screen. \
Reply with the answer only: no preamble, no restating the question, no markdown \
unless the content is code. Be concise. If the selection is not a question, \
do the most helpful obvious thing (explain it, fix it, or summarize it).";