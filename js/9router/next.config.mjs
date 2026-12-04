import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";
import { existsSync } from "node:fs";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
// Next bundles its own webpack; there is no top-level `webpack` dependency.
const { NormalModuleReplacementPlugin } = require("next/dist/compiled/webpack/webpack.js").webpack;

const projectRoot = dirname(fileURLToPath(import.meta.url));
// CLI bundling needs workspace root so tracing includes hoisted node_modules (slim ~50MB).
// Docker / default uses projectRoot so server.js lands at /app/server.js (not nested).
const tracingRoot = process.env.NEXT_TRACING_ROOT_MODE === "workspace"
  ? join(projectRoot, "..")
  : projectRoot;
const proxyClientMaxBodySize = process.env.NINEROUTER_PROXY_CLIENT_MAX_BODY_SIZE || "128mb";

/** @type {import('next').NextConfig} */
const nextConfig = {
  distDir: process.env.NEXT_DIST_DIR || ".next",
  output: "standalone",
  // `open` must stay external. It derives its own directory from `import.meta.url`, and
  // webpack replaces that with the absolute path of the BUILD machine as a string literal.
  // A release built on macOS therefore ships `file:///Users/.../open/index.js`, which
  // `fileURLToPath` rejects on Windows ("File URL path must be absolute" — no drive
  // letter). That throw happens at module scope, so every consumer of `open` dies on
  // import — including xAI/Grok token refresh, which loads the OAuth service that imports
  // it. Keeping it external preserves the real `import.meta.url` at runtime.
  // @aws-sdk/credential-providers must stay external for the same class of reason: it reads
  // ~/.aws/config and the SSO token cache from disk at runtime and resolves its credential
  // plugins by dynamic require, neither of which survives bundling.
  // wreq-js resolves its rust native binding by relative require paths from its own
  // package dir — bundling breaks those paths ("Failed to load native module").
  // undici must stay external too: webpack's vendored copy drops the per-request
  // `dispatcher` connect options (ecdhCurve) — the built server then RSTs on
  // DPI-shaped networks while the dev server (real undici) passes.
  serverExternalPackages: ["better-sqlite3", "sql.js", "node:sqlite", "bun:sqlite", "open", "@aws-sdk/credential-providers", "wreq-js", "undici"],
  turbopack: {
    root: tracingRoot
  },
  outputFileTracingRoot: tracingRoot,
  outputFileTracingIncludes: {
    // serverExternalPackages keeps undici external; dynamic import("undici")
    // alone doesn't pull it into the trace, so force-ship the real package.
    "*": ["./node_modules/undici/**/*"]
  },
  outputFileTracingExcludes: {
    "*": ["./gitbook/**/*"]
  },
  images: {
    unoptimized: true
  },
  // JS project — tsconfig.json exists only so rust-anything resolves the
  // `@/`/`open-sse` path aliases. Route-handler type strictness is not
  // enforced here; don't let `next build` type-check.
  typescript: {
    ignoreBuildErrors: true
  },
  env: {},
  experimental: {
    // #1529/#1572: LLM clients can send long context or base64 image payloads through /v1 rewrites.
    proxyClientMaxBodySize,
    // Cache fetch responses across HMR refreshes for faster dev reloads.
    serverComponentsHmrCache: true,
    // Tree-shake heavy barrel imports to cut compile + bundle size
    optimizePackageImports: ["@xyflow/react", "@dnd-kit/core", "@dnd-kit/sortable", "material-symbols", "marked"],
  },
  webpack: (config, { isServer }) => {
    // Ignore fs/path modules in browser bundle
    if (!isServer) {
      config.resolve.fallback = {
        ...config.resolve.fallback,
        fs: false,
        path: false,
      };
    }
    // Exclude non-source dirs from watcher to reduce inotify load
    config.watchOptions = {
      ...config.watchOptions,
      aggregateTimeout: 300,
      ignored: /[\\/](node_modules|\.git|logs|\.next|\.next-cli-build|gitbook|cli|open-sse\.old|tests|docs)[\\/]/,
    };
    // rust-anything shims. Server: `require("...rust/<crate>/index.cjs")` ->
    // generated rust-runtime/<crate>.js shim that loads the real .node at
    // runtime (webpack can't parse .node; see rust-runtime/load.js).
    // Client: rust-runtime/<crate>.js -> rust-runtime/browser/<crate>.js JS
    // fallback — napi binaries can't run in the browser. A crate without a
    // browser/ file fails the client build loudly (intended: isomorphic
    // modules must not be napi-only).
    config.plugins.push(
      new NormalModuleReplacementPlugin(
        /rust-runtime[/\\]([^/\\]+)\.js$/,
        (resource) => {
          if (resource.context.includes("node_modules")) return;
          const crate = resource.request.match(/rust-runtime[/\\]([^/\\]+)\.js$/)?.[1];
          if (!crate) return;
          const target = isServer
            ? join(projectRoot, "rust-runtime", `${crate}.js`)
            : join(projectRoot, "rust-runtime", "browser", `${crate}.js`);
          if (isServer || existsSync(target)) {
            resource.request = target.replace(/\\/g, "/");
          }
        }
      ),
      new NormalModuleReplacementPlugin(
        /rust[/\\][^/\\]+[/\\]index\.cjs$/,
        (resource) => {
          if (!isServer) return;
          if (resource.context.includes("node_modules")) return;
          const crate = resource.request.match(/rust[/\\]([^/\\]+)[/\\]index\.cjs$/)?.[1];
          if (!crate) return;
          resource.request = join(projectRoot, "rust-runtime", `${crate}.js`).replace(/\\/g, "/");
        }
      )
    );
    return config;
  },
  async rewrites() {
    return [
      {
        source: "/v1/v1/:path*",
        destination: "/api/v1/:path*"
      },
      {
        source: "/v1/v1",
        destination: "/api/v1"
      },
      {
        source: "/codex/:path*",
        destination: "/api/v1/responses"
      },
      {
        source: "/responses",
        destination: "/api/v1/responses"
      },
      {
        source: "/systemone",
        destination: "/api/v1/systemone"
      },
      {
        source: "/v1beta/:path*",
        destination: "/api/v1beta/:path*"
      },
      {
        source: "/v1beta",
        destination: "/api/v1beta"
      },
      {
        source: "/v1/:path*",
        destination: "/api/v1/:path*"
      },
      {
        source: "/v1",
        destination: "/api/v1"
      }
    ];
  }
};

export default nextConfig;
