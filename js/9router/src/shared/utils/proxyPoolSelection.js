import rustSharedUtils from "../../../rust-runtime/shared-utils.js"

// Rust port: rust/shared-utils. The JS bodies are disabled; Rust errors propagate.
export function filterProxyPools(pools, status) {
  return rustSharedUtils.filterProxyPools(pools, status);
}

// Bulk actions must never include rows hidden by the current filter.
export function getVisibleProxyPoolSelection(pools, selectedIds) {
  return rustSharedUtils.getVisibleProxyPoolSelection(pools, selectedIds);
}

export function updateProxyPoolSelection(pools, selectedIds, options) {
  return rustSharedUtils.updateProxyPoolSelection(pools, selectedIds, options);
}
