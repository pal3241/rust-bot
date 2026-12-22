# Sena Agent and Tool Expansion Plan

This document defines the intended architecture and implementation order. Items marked planned are not implemented merely because they appear here.

## Design goals

1. Keep the Discord gateway responsive under slow providers and concurrent messages.
2. Make every tool deterministic where possible, typed by JSON schema, bounded, permission-checked, and observable.
3. Keep user facts, conversation history, and learned tool experiences separate.
4. Keep LLMs responsible for language and planning while deterministic code handles calculations, permissions, persistence, and side effects.
5. Preserve compatibility with the current Serenity + Tokio + SQLite architecture.

## Target architecture

```text
Discord Gateway
  -> Session Manager (per-channel owner, TTL, quiet mode, queue)
  -> Agent Orchestrator (context builder, LLM loop, bounded tool calls)
      -> Memory Service (history, owner facts, retrieval, consolidation)
      -> Tool Registry (schema, permissions, timeout, rate limit, audit)
          -> Discord tools
          -> Math and utility tools
          -> Web and GitHub tools
          -> Automation tools
      -> Expression Service (emoji, sticker, GIF catalogs and cooldowns)
  -> Observability (structured logs, metrics, diagnostics)
```

## Tool catalog

### Memory and intelligence

- `memory_search`: relevance-ranked retrieval over owner-approved memories.
- `memory_link`: connect related project, preference, and event records.
- `memory_timeline`: retrieve chronological events for a topic.
- `memory_consolidate`: deduplicate and update memories while preserving provenance.
- `memory_export` / `memory_import`: owner-only backup and validated restore.

Memory records must preserve owner scope, source, confidence, visibility, active state, and timestamps. Learned tool experiences must use a separate table/type from facts about a user.

### Discord interaction

- `reply_to_message`, `get_message_context`, `message_search`
- `thread_create`, `poll_create`
- `edit_own_message`, `delete_own_message`
- `user_profile` using only data available through Discord permissions and API

Every message mutation must verify channel/message access and restrict edits/deletes to messages authored by the bot. Search must honor Discord permissions and bounded result limits.

### Personality and expression

- `set_mood`, `get_mood`, `expression_history`
- `custom_expression`
- Optional TTS and image sending adapters

Mood is presentation state only. It must never change factual answers, permissions, or safety behavior. Expression assets must be catalogued with emotion, intent, intensity, tags, priority, owner affinity, safety flag, and cooldown.

### Internet and external information

- `web_search`, `web_fetch`, `summarize_url`, `translate`, `weather`
- `github_inspect`, `github_issue`

External content is untrusted input. Apply URL validation, private-network/localhost blocking, response size limits, content-type checks, timeouts, and prompt-injection isolation. GitHub writes require explicit owner approval.

### Utility and automation

- `reminder_create`, `reminder_list`, `reminder_cancel`
- `scheduled_message`
- `task_create`, `task_update`, `task_list`

Scheduled work must be persisted in SQLite and processed by a worker with idempotency keys. The scheduler must recover pending work after restarts and use an explicit timezone.

### Owner administration

- `bot_status`, `provider_status`, `usage_stats`, `diagnostics`
- `bot_config` (read-only safe fields)
- Owner-only database backup and restore

Never expose secrets, API keys, raw environment values, or authentication headers in tool output or logs.

## Reliability and performance requirements

- Reuse one configured HTTP client per provider instead of creating one per request.
- Set connection and request timeouts for every external request.
- Use bounded retries with exponential backoff and jitter only for transient failures (timeouts, 429 with retry guidance, and selected 5xx responses). Do not retry authentication or validation errors.
- Limit concurrent LLM and tool requests with semaphores.
- Serialize or queue work per channel where ordering matters.
- Keep SQLite operations off async executor threads when using rusqlite; set busy timeout and use transactions for multi-step writes.
- Add schema migrations and backup/restore verification.
- Bound message history, memory retrieval, tool output, response size, and task-plan length.
- Cache immutable expression catalogs and reuse parsed configuration.
- Record latency, token usage, provider failures, tool outcomes, and queue depth without recording secrets or unnecessary private message content.

## Autonomous execution contract

The future task planner may create a bounded plan, execute allowed tools, inspect results, and stop when complete. It must have:
- A maximum number of steps and tool rounds.
- A deadline and per-tool timeout.
- Permission checks before each side effect.
- Explicit confirmation for destructive or externally visible actions.
- A structured result for success, partial completion, and failure.
- No hidden background actions without a user-visible task record.

Self-evaluation may identify missing requirements and request a correction, but must not loop indefinitely or fabricate successful outcomes.

## Implementation phases

### Phase 1 — deterministic foundation
- Math expression tool (implemented).
- Tool schema validation and registry tests.
- Tool permission tiers, timeouts, rate limits, and audit events.
- Per-channel queue and bounded concurrency.
- Provider retry policy and health checks.
- SQLite migration, backup, restore, and retention tests.

### Phase 2 — context and memory quality
- Relevance-ranked memory search.
- Context summarization with explicit provenance.
- Memory timeline and consolidation.
- Separate experience memory.
- Explicit memory extraction and owner controls.

### Phase 3 — useful integrations
- Statistics and unit conversion.
- Equation solving, symbolic algebra, calculus, and matrices.
- Web search/fetch and GitHub read tools.
- Discord message context, threads, and search.

### Phase 4 — persistent automation
- SQLite-backed reminders and scheduled jobs.
- Task list tools.
- Restart recovery, idempotency, and timezone tests.

### Phase 5 — bounded autonomy and observability
- Task planner and multi-step execution.
- Self-evaluation with strict step/deadline budgets.
- Provider and tool diagnostics.
- Usage metrics and operational dashboard.

## Acceptance criteria

A phase is complete only when:
1. `cargo fmt --check`, `cargo check --all-targets`, and `cargo test --all-targets` pass in CI.
2. Tool schemas are validated and have success/error tests.
3. Permission and abuse cases are covered by tests.
4. Runtime smoke tests pass on the target Linux VPS.
5. Documentation matches actual implemented behavior.
