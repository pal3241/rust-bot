# Roadmap

## Phase 1 — text agent
- [x] Redact KLIPY request URLs from request errors
- [x] Disable implicit mention parsing for model replies
- [x] Split long Discord replies below the 2000-character limit
- [x] Rust crate and configuration
- [x] Serenity text gateway
- [x] OpenRouter and NVIDIA NIM selection
- [x] Native tool calling with bounded multi-round execution
- [x] Tool trait and registry
- [x] JSON-file conversation history and owner-scoped memory
- [x] Atomic JSON file persistence
- [x] Basic emoji expression
- [x] GIF search/send and guild sticker discovery
- [ ] Compile and runtime verification on Linux VPS
- [x] Native sticker sending
- [ ] Mocked provider integration tests

## Phase 2 — agent quality
- [ ] Per-user session isolation
- [ ] Memory extraction and explicit memory intent
- [ ] Tool permission tiers, timeouts and audit logs
- [ ] GIF provider abstraction and local fallback
- [ ] Custom emoji catalog and cooldowns
- [ ] Personality configuration

## Phase 3 — extensibility
- [ ] External module contract
- [ ] Reactions, message search and thread tools
- [ ] Provider fallback and model routing
- [ ] Observability

Deferred: dashboard, music, scheduler, STT, Whisper, TTS, RVC, voice and vision.
