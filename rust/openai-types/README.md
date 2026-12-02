# openai-types

Shared OpenAI chat-completion domain types for the `rust/*` migration
crates — the `Chunk` / `Choice` / `Delta` / `Message` / `ToolCall` /
`Usage` / `FinishReason` shapes planned in
`docs/migration/real-crate-migration.md` §2.3.

Pure Rust (`serde`/`serde_json` only): no napi, no JS semantics.
Consumed as a path dependency by the per-module crates as they convert
to the real-crate pattern.

```sh
cargo build && cargo test
```
