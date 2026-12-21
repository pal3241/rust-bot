# Architecture

Discord Gateway (Serenity) -> message router -> Agent Runtime -> OpenAI-compatible chat completions -> Tool Registry -> Discord/JSON memory tools -> final response -> Expression selector.

- Rust + Tokio; no Python runtime.
- OpenRouter and NVIDIA NIM share an OpenAI-compatible transport adapter.
- Native function calling runs in a bounded multi-round loop.
- Every tool implements the Tool trait and publishes a JSON schema.
- Rust validates tool arguments and permissions; model output is not an authorization boundary.
- JSON file storage keeps channel conversation history and durable owner memories in `data/sena.json` by default.
- Writes use a temporary file followed by rename to reduce partial-write corruption risk.
- Owner memory is isolated by Discord user ID.
- JSON storage is intended for a small bot with modest traffic, not large archives or multi-process writes.
- Voice, STT, Whisper, TTS, RVC, vision, music and dashboard are deferred.

Initial tools: find_gif, send_gif, list_stickers, use_sticker, remember, recall_memory, forget_memory.
