import path from "node:path";
import { pathToFileURL } from "node:url";
const ROOT = "C:/Users/dang.tran/Documents/Projects/openproxy-rust-next/js/9router";
export async function resolve(specifier, context, next) {
  if (specifier === "open-sse" || specifier.startsWith("open-sse/")) {
    const rel = specifier === "open-sse" ? "open-sse/index.js" : "open-sse/" + specifier.slice("open-sse/".length);
    return { url: pathToFileURL(path.join(ROOT, rel)).href, shortCircuit: true };
  }
  if (specifier.startsWith("@/")) {
    return { url: pathToFileURL(path.join(ROOT, "src", specifier.slice(2))).href, shortCircuit: true };
  }
  return next(specifier, context);
}
