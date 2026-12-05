// Runtime loader for rust-anything native modules (`rust/<crate>/index.cjs`
// + sibling `.node`). Next.js/webpack cannot bundle the `.node` binaries, so
// next.config.mjs rewrites every `require("...rust/<crate>/index.cjs")` to
// `rust-runtime/<crate>.js`, which lands here.
//
// The real artifacts live OUTSIDE the Next project root (monorepo `rust/`),
// so nft tracing cannot ship them; `scripts/copy-standalone-assets.mjs`
// (postbuild) and `cli/scripts/build-cli.js` copy the needed crates next to
// the standalone server instead. Candidates, first hit wins:
//   1. <dir of server.js>/rust        — standalone root / packaged cli/app
//   2. <cwd>/rust                     — cwd == standalone dir
//   3. <cwd>/../../rust               — monorepo dev checkout (js/9router → repo root)
//   4. <this file>/../../../rust      — unbundled (vitest / plain node): js/9router/rust-runtime → repo root
//
// `createRequire` is used so webpack leaves the absolute-path require alone
// and Node resolves `./<name>.node` relative to the real index.cjs on disk.
//
// `loadRust` is LAZY: it returns a Proxy that defers `require(index.cjs)`
// (and therefore the `.node` binary) until the first property access, so
// importing ~150 shims no longer pays the native load cost for modules that
// are never called. `loadRustEager` keeps the old require-at-import
// semantics for callers that need them.

const fs = require("fs");
const path = require("path");
const { createRequire } = require("module");

const nodeRequire = createRequire(path.join(process.cwd(), "noop.js"));

function rustRoots() {
  const roots = [];
  const entry = process.argv[1];
  if (entry) roots.push(path.join(path.dirname(path.resolve(entry)), "rust"));
  roots.push(path.join(process.cwd(), "rust"));
  roots.push(path.resolve(process.cwd(), "..", "..", "rust"));
  roots.push(path.resolve(__dirname, "..", "..", "..", "rust"));
  return roots;
}

const warned = new Set();
function loadRustEager(crate) {
  for (const root of rustRoots()) {
    const entry = path.join(root, crate, "index.cjs");
    if (fs.existsSync(entry)) return nodeRequire(entry);
  }
  if (!warned.has(crate)) {
    warned.add(crate);
    console.error(`[rust-runtime] module "${crate}" not found; looked in:\n  ${rustRoots().map((r) => path.join(r, crate)).join("\n  ")}`);
  }
  throw new Error(`9router: rust module "${crate}" not found (no index.cjs under rust roots)`);
}

// Lazy wrapper: every trap forces the real load exactly once, then delegates.
// A missing crate still throws the same Error — just at first access instead
// of at require() time (no silent fallback).
function loadRust(crate) {
  let loaded = false;
  let real; // the eager exports object, once loaded
  const ensure = () => {
    if (!loaded) {
      loaded = true;
      real = loadRustEager(crate);
    }
    return real;
  };
  // Target is a plain extensible object so every reported property can be
  // configurable (proxy invariant) regardless of the native module's
  // descriptor flags.
  return new Proxy(Object.create(null), {
    get(_t, prop) {
      // `__esModule` is read by ESM-CJS interop (vite-node, webpack) on every
      // import. Real index.cjs modules never set it, and answering without
      // loading keeps `import x from "<shim>"` lazy — x stays this proxy.
      if (prop === "__esModule") return undefined;
      // `then` is read by promise/await interop; loading here is correct —
      // a thenable check on a module namespace is meaningless anyway.
      return Reflect.get(ensure(), prop);
    },
    set(_t, prop, value) {
      return Reflect.set(ensure(), prop, value);
    },
    deleteProperty(_t, prop) {
      return Reflect.deleteProperty(ensure(), prop);
    },
    has(_t, prop) {
      if (prop === "__esModule") return false;
      return Reflect.has(ensure(), prop);
    },
    ownKeys() {
      return Reflect.ownKeys(ensure());
    },
    getOwnPropertyDescriptor(_t, prop) {
      if (prop === "__esModule") return undefined;
      const d = Reflect.getOwnPropertyDescriptor(ensure(), prop);
      // Proxy invariant: reporting a non-configurable property requires it to
      // exist on the (empty) target. Force configurable — the target is
      // extensible, so this is always legal.
      return d ? { ...d, configurable: true } : undefined;
    },
    getPrototypeOf() {
      return Reflect.getPrototypeOf(ensure());
    },
    setPrototypeOf(_t, proto) {
      return Reflect.setPrototypeOf(ensure(), proto);
    },
    isExtensible() {
      return Reflect.isExtensible(ensure());
    },
    preventExtensions() {
      return Reflect.preventExtensions(ensure());
    },
    defineProperty(_t, prop, desc) {
      return Reflect.defineProperty(ensure(), prop, desc);
    },
  });
}

module.exports = { loadRust, loadRustEager };
