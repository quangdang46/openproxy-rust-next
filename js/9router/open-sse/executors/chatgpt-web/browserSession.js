// ChatGPT Web browser session (clean-room, direct-conversation path).
//
// A logged-in first-party page owns every challenge: ChatGPT's own module
// executes Sentinel, Turnstile, proof-of-work, cookies, and conduit
// preparation. Callers receive only the sanitized stream result. The 9router
// port keeps just the direct `/f/conversation` path used by the clean-room
// adapter (the shared-WebSocket handoff flow is not wired here).

import { createRequire } from "node:module";

import { executeChatGptWebFirstPartyTurn } from "./firstParty.js";

const require = createRequire(import.meta.url);
const rustBrowserSession = require("../../../../../rust/chatgpt-web-browser-session/index.cjs");

const CHATGPT_WEB_ORIGIN = "https://chatgpt.com";
const DEFAULT_TURN_TIMEOUT_MS = 180000;

function requirePrompt(value) {
  if (typeof value !== "string" || !value.trim()) {
    throw new Error("ChatGPT Web browser turn requires a non-empty prompt");
  }
  return value;
}

function requireFirstPartyUrl(value) {
  let url;
  try {
    url = new URL(value);
  } catch {
    throw new Error("ChatGPT Web browser session requires a valid URL");
  }
  if (url.origin !== CHATGPT_WEB_ORIGIN) {
    throw new Error("ChatGPT Web browser session requires the first-party chatgpt.com origin");
  }
}

/** Decode the direct first-party `/f/conversation` SSE body. */
// Rust port: rust/chatgpt-web-browser-session. The JS body is disabled; Rust errors propagate.
export function parseChatGptWebDirectConversation(sseText) {
  return rustBrowserSession.parseChatGptWebDirectConversation(sseText);
}

/**
 * Playwright binding for a logged-in ChatGPT page. ChatGPT's own loaded module
 * performs auth and Sentinel inside the page; the hot path never touches the
 * composer, model picker, attachment input, cookies, or bearer tokens.
 */
export class PlaywrightChatGptWebBrowserSession {
  constructor(page, options = {}) {
    this.page = page;
    this.pageUrl = options.pageUrl ?? "https://chatgpt.com/?temporary-chat=true";
    this.selection = options.selection;
    this.closePageOnCleanup = options.closePageOnCleanup === true;
    this.executePageRequest = options.executePageRequest ?? executeChatGptWebFirstPartyTurn;
  }

  url() {
    return this.pageUrl;
  }

  async start() {
    requireFirstPartyUrl(this.pageUrl);
    const cleanup = async () => {
      if (this.closePageOnCleanup) await this.page.close().catch(() => {});
    };
    try {
      let currentIsFirstParty = false;
      try {
        currentIsFirstParty = new URL(this.page.url()).origin === CHATGPT_WEB_ORIGIN;
      } catch {
        currentIsFirstParty = false;
      }
      if (!currentIsFirstParty) {
        await this.page.goto(this.pageUrl, { waitUntil: "domcontentloaded", timeout: 30000 });
      }
      requireFirstPartyUrl(this.page.url());
      return cleanup;
    } catch (error) {
      await cleanup();
      throw error;
    }
  }

  async submitPrompt(request) {
    if (!this.selection) throw new Error("ChatGPT Web direct request requires a model selection");
    requireFirstPartyUrl(this.page.url());
    return this.executePageRequest(
      this.page,
      {
        prompt: requirePrompt(request.prompt),
        attachments: request.attachments,
        selection: this.selection,
        pluginHints: request.pluginHints ?? [],
      },
      { signal: request.signal }
    );
  }
}

/** Run one turn while the first-party browser remains the sole challenge and auth owner. */
export async function runChatGptWebBrowserTurn(session, request) {
  if (request.signal?.aborted) throw new Error("ChatGPT Web browser turn aborted");
  const prompt = requirePrompt(request.prompt);
  requireFirstPartyUrl(session.url());
  const timeoutMs = request.timeoutMs ?? DEFAULT_TURN_TIMEOUT_MS;
  if (!Number.isFinite(timeoutMs) || timeoutMs <= 0) {
    throw new Error("ChatGPT Web browser turn requires a positive timeout");
  }

  let cleanup = null;
  let timer;
  const timedOut = new Promise((_, reject) => {
    timer = setTimeout(() => reject(new Error("ChatGPT Web browser turn timed out")), timeoutMs);
    timer.unref?.();
  });
  try {
    const turn = (async () => {
      cleanup = await session.start();
      const directResponse = await session.submitPrompt({
        prompt,
        attachments: request.attachments ?? [],
        pluginHints: request.pluginHints ?? [],
        signal: request.signal,
      });
      return parseChatGptWebDirectConversation(directResponse);
    })();
    void turn.catch(() => {});
    return await Promise.race([turn, timedOut]);
  } finally {
    clearTimeout(timer);
    await cleanup?.();
  }
}
