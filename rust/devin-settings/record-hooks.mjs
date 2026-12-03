// ESM resolve hooks: redirect next/server + next/headers to local stubs so
// `rust-anything record` can import Next.js route modules under plain node.
const STUBS = {
  "next/server": new URL("./stubs/next-server.mjs", import.meta.url).href,
  "next/headers": new URL("./stubs/next-headers.mjs", import.meta.url).href,
};
export async function resolve(specifier, context, next) {
  if (Object.hasOwn(STUBS, specifier)) {
    return { url: STUBS[specifier], shortCircuit: true };
  }
  return next(specifier, context);
}
