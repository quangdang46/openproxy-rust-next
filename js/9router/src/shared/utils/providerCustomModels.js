import rustSharedUtils from "../../../rust-runtime/shared-utils.js"

// Rust port: rust/shared-utils. The JS body is disabled; Rust errors propagate.
// The non-Qoder passthrough stays in JS so callers keep the same array
// reference (the wire returns a serialized copy).
export function applyQoderModelNames(models, customModels, providerAlias) {
  if (providerAlias !== "qd" && providerAlias !== "qdcn") return models;
  return rustSharedUtils.applyQoderModelNames(models, customModels, providerAlias);
}

export function getProviderCustomModelRows(args) {
  return rustSharedUtils.getProviderCustomModelRows(args);
}
