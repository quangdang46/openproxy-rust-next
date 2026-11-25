import kiroSessionReplayRust from "../../../../rust/kiro-session-replay/index.cjs";

/**
 * Preserve Kiro cacheability by freezing the first user message (`msg0`) for a
 * session, replaying that exact message as the first history user on later
 * turns, and injecting volatile current-time context only into the current turn.
 *
 * Rust port: `rust/kiro-session-replay` (behavioral spec:
 * docs/behavioral-spec/04-core-engine/kiro-session-replay.md).
 */
export function applyKiroSessionReplay(opts) {
  return kiroSessionReplayRust.applyKiroSessionReplay(opts);
}

export function clearKiroSessionReplayStore() {
  return kiroSessionReplayRust.clearKiroSessionReplayStore();
}
