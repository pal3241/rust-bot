# Architecture

Discord Gateway (Serenity) -> message router -> Agent Runtime -> OpenAI-compatible chat completions -> Tool Registry -> Discord/SQLite tools -> final response -> Expression selector.

- Rust + Tokio; no Python runtime.
- OpenRouter and NVIDIA NIM share an OpenAI-compatible transport adapter.
- Native function calling runs in a bounded multi-round loop.
- Every tool implements the Tool trait and publishes a JSON schema.
- Rust validates tool arguments and permissions; model output is not an authorization boundary.
- SQLite stores channel conversation history and durable owner memories.
- Owner memory is isolated by Discord user ID.
- Voice, STT, Whisper, TTS, RVC, vision, music and dashboard are deferred.

Initial tools: find_gif, send_gif, list_stickers, remember, recall_memory, forget_memory.
