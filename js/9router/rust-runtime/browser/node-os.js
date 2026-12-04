// Browser stubs for the subset of node:os used by rust-runtime/browser/impl
// files (open-sse/config/appConstants.js, open-sse/providers/shared.js).
// Values are approximations — only used for UA strings / platform enums in
// client-side display code; the server build uses the real node:os.

export function platform() {
  if (typeof navigator === "undefined") return "linux";
  const p = navigator.platform || navigator.userAgent || "";
  if (/Win/i.test(p)) return "win32";
  if (/Mac/i.test(p)) return "darwin";
  return "linux";
}

export function arch() {
  return "x64";
}

export function hostname() {
  if (typeof location !== "undefined" && location.hostname) return location.hostname;
  return "localhost";
}
