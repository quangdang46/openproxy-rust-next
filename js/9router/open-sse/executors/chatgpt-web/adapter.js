// ChatGPT Web clean-room executor adapter.
//
// Validates the storage state (cookies + localStorage), flattens the prompt,
// resolves the UI model selection, and drives one browser turn through the
// pooled headless context (Sentinel/PoW is solved in-page, so no real window
// is needed).

import { createHash, randomUUID } from "node:crypto";
import { existsSync } from "node:fs";
import { join } from "node:path";
import { createRequire } from "node:module";

import { acquireBrowserContext, openPage } from "../../services/browserPool.js";
import { resolveChatGptWebAttachments } from "./attachments.js";
import { PlaywrightChatGptWebBrowserSession, runChatGptWebBrowserTurn } from "./browserSession.js";
import { buildToolModeResponse } from "../chatgptWebTools.js";

const require = createRequire(import.meta.url);
const rustAdapter = require("../../../../../rust/chatgpt-web-adapter/index.cjs");

const CHATGPT_WEB_PAGE_URL = "https://chatgpt.com/?temporary-chat=true";

// Rust port: rust/chatgpt-web-adapter. The JS body is disabled; Rust errors propagate.
export function normalizeChatGptWebStorageState(value) {
  return rustAdapter.normalizeChatGptWebStorageState(value);
}

// Rust port: rust/chatgpt-web-adapter. The JS body is disabled; Rust errors propagate.
export function chatGptWebStorageStateFromCookieHeader(raw) {
  return rustAdapter.chatGptWebStorageStateFromCookieHeader(raw);
}

// Rust port: rust/chatgpt-web-adapter. The JS body is disabled; Rust errors propagate.
export function prepareChatGptWebBrowserRequest(model, body) {
  return rustAdapter.prepareChatGptWebBrowserRequest(model, body);
}

// Rust port: rust/chatgpt-web-adapter. The JS body is disabled; Rust errors propagate.
export function resolveChatGptWebPluginHints(value) {
  return rustAdapter.resolveChatGptWebPluginHints(value);
}

// Rust port: rust/chatgpt-web-adapter. The JS body is disabled; Rust errors propagate.
export function readStorageState(credentials) {
  return rustAdapter.readStorageState(credentials);
}

function optionalString(value) {
  return typeof value === "string" && value.trim() ? value.trim() : undefined;
}

export function resolveChatGptWebChromeExecutable(explicit) {
  const env = process.env;
  const candidates = [
    explicit,
    env.CHATGPT_WEB_CHROME_PATH,
    env.CHROME_PATH,
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    "/usr/bin/google-chrome",
    "/usr/bin/google-chrome-stable",
    "/usr/bin/chromium",
    "/usr/bin/chromium-browser",
    ...(env.PROGRAMFILES
      ? [join(env.PROGRAMFILES, "Google", "Chrome", "Application", "chrome.exe")]
      : []),
    ...(env["PROGRAMFILES(X86)"]
      ? [join(env["PROGRAMFILES(X86)"], "Google", "Chrome", "Application", "chrome.exe")]
      : []),
    ...(env.LOCALAPPDATA
      ? [join(env.LOCALAPPDATA, "Google", "Chrome", "Application", "chrome.exe")]
      : []),
  ];
  return candidates.find((candidate) => Boolean(candidate?.trim() && existsSync(candidate.trim())));
}

export async function createDefaultSession(input) {
  const digest = createHash("sha256")
    .update(input.connectionId)
    .update("\0")
    .update(JSON.stringify(input.storageState))
    .digest("hex");
  const pooled = await acquireBrowserContext(`chatgpt-web-cleanroom:${digest}`, {
    cookieDomain: "chatgpt.com",
    storageState: input.storageState,
    userAgent: input.userAgent,
    locale: input.locale,
    timezone: input.timezone,
    warmupUrl: CHATGPT_WEB_PAGE_URL,
    // Headless works for the picture_v2 pipeline (verified live); a headed
    // window buys nothing and needs an X server on Linux hosts.
    headless: true,
    executablePath: input.chromeExecutablePath,
  });
  const page =
    pooled.warmupPage && !pooled.warmupPage.isClosed() ? pooled.warmupPage : await openPage(pooled);
  if (pooled.warmupPage !== page) pooled.warmupPage = page;
  return new PlaywrightChatGptWebBrowserSession(page, {
    pageUrl: CHATGPT_WEB_PAGE_URL,
    selection: input.selection,
    closePageOnCleanup: false,
  });
}

export function buildChatGptWebOpenAiResponse(model, result, stream, metadata = {}) {
  const id = metadata.id ?? `chatcmpl-${randomUUID()}`;
  const created = metadata.created ?? Math.floor(Date.now() / 1000);
  if (!stream) {
    return Response.json({
      id,
      object: "chat.completion",
      created,
      model,
      choices: [
        {
          index: 0,
          message: { role: "assistant", content: result.text },
          finish_reason: "stop",
        },
      ],
    });
  }

  const chunks = [
    {
      id,
      object: "chat.completion.chunk",
      created,
      model,
      choices: [{ index: 0, delta: { role: "assistant" }, finish_reason: null }],
    },
    {
      id,
      object: "chat.completion.chunk",
      created,
      model,
      choices: [{ index: 0, delta: { content: result.text }, finish_reason: null }],
    },
    {
      id,
      object: "chat.completion.chunk",
      created,
      model,
      choices: [{ index: 0, delta: {}, finish_reason: "stop" }],
    },
  ];
  return new Response(
    chunks.map((chunk) => `data: ${JSON.stringify(chunk)}\n\n`).join("") + "data: [DONE]\n\n",
    { headers: { "Content-Type": "text/event-stream; charset=utf-8" } }
  );
}

export async function executeChatGptWebCleanRoom(input) {
  const prepared = prepareChatGptWebBrowserRequest(input.model, input.body);
  const attachments = await resolveChatGptWebAttachments(prepared.attachments);
  const storageState = readStorageState(input.credentials);
  const connectionId = optionalString(input.credentials.connectionId);
  if (!connectionId) throw new Error("ChatGPT Web clean-room adapter requires a connection ID");
  const providerData = input.credentials.providerSpecificData;
  const session = await createDefaultSession({
    connectionId,
    storageState,
    selection: prepared.selection,
    userAgent: optionalString(providerData?.customUserAgent),
    locale: optionalString(providerData?.locale),
    timezone: optionalString(providerData?.timezone),
    chromeExecutablePath: resolveChatGptWebChromeExecutable(
      optionalString(providerData?.chromeExecutablePath)
    ),
  });
  const result = await runChatGptWebBrowserTurn(session, {
    prompt: prepared.prompt,
    attachments,
    pluginHints: resolveChatGptWebPluginHints(providerData?.pluginHints),
    signal: input.signal,
  });
  if (!prepared.hasTools) {
    return buildChatGptWebOpenAiResponse(input.model, result, input.stream);
  }
  // Tool mode: parse the `<tool>` blocks the model wrote back into OpenAI
  // tool_calls, then replay the completion as JSON or a terminal SSE chunk.
  const buffered = buildChatGptWebOpenAiResponse(input.model, result, false);
  return buildToolModeResponse(buffered, prepared.requestedTools, input.stream, {
    idSeed: "cgpt",
    cid: `chatcmpl-${randomUUID()}`,
    created: Math.floor(Date.now() / 1000),
    model: input.model,
  });
}
