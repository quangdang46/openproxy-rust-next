// Deterministic oracle for open-sse/executors/deepseek-web-done-terminator.js.
//
// The module's only pure, return-value-observable surface is the
// createFinishOnceGuard state machine: `finishOnce` is
//   if (streamFinished) return; streamFinished = true; try { finish() } catch {}
// The guard object itself is closures (not serializable through the bridge),
// so the transition is modeled as an explicit step over a plain state object —
// `finishOnceStep({finished}) -> {finished, invoked}` is exactly the guard's
// decision, and `hasFinished` is `state.finished`.
//
// js_only (not in this oracle): DEEPSEEK_FINISHED_DRAIN_MS is a const (not a
// function export); createFinishedDrainScheduler / scheduleFinishAfterDrain /
// clearFinishedDrain / isDrainPending are setTimeout/clearTimeout state —
// timers, stays JS.

// Mirrors `createFinishOnceGuard`: first call flips finished and invokes the
// callback (swallowing its throw); later calls are no-ops.
export function finishOnceStep(state) {
  const finished = !!(state && state.finished);
  if (finished) return { finished: true, invoked: false };
  // The real guard wraps finish() in try/catch — invocation outcome is a
  // side effect, so `invoked` reports only that the callback was entered.
  return { finished: true, invoked: true };
}

// `hasFinished: () => streamFinished` — reads the same flag.
export function hasFinished(state) {
  return !!(state && state.finished);
}
