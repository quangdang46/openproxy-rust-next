/**
 * Grok CLI / Grok Build usage handler
 *
 * Source of truth: official grok-shell/grok-pager traffic to cli-chat-proxy.grok.com
 *   GET /v1/billing?format=credits
 *   GET /v1/user?include=subscription
 *
 * Observed billing shape (protobuf-json style `{ val: number }`):
 * {
 *   config: {
 *     currentPeriod: { type: "USAGE_PERIOD_TYPE_WEEKLY", start, end },
 *     onDemandCap: { val },
 *     onDemandUsed: { val },
 *     prepaidBalance: { val },
 *     isUnifiedBillingUser: true,
 *     billingPeriodStart, billingPeriodEnd
 *   }
 * }
 *
 * Exhausted free/promo accounts return cap=0/used=0/prepaid=0 and chat 402s with
 * personal-team-blocked:spending-limit. Paid/sub accounts surface non-zero cap
 * or prepaidBalance; richer credit fields are parsed opportunistically if present.
 */

import { proxyAwareFetch } from "../../utils/proxyFetch.js";
import { U, toFiniteNumber } from "./shared.js";
import { createRequire } from "node:module";
import {
  GROK_CLI_CLIENT_IDENTIFIER,
  GROK_CLI_USER_AGENT,
  GROK_CLI_VERSION,
} from "../../config/grokCli.js";
import { decodeGrokCreditsFrame } from "./grokCliQuotaFrame.js";

const require = createRequire(import.meta.url);
const rustUsageServices = require("../../../../../rust/usage-services/index.cjs");

const USAGE = U("grok-cli");
const BILLING_URL = USAGE.url || "https://cli-chat-proxy.grok.com/v1/billing?format=credits";
const USER_URL = USAGE.userUrl || "https://cli-chat-proxy.grok.com/v1/user?include=subscription";

// SuperGrok weekly pool.
const GRPC_CREDITS_URL =
  "https://grok.com/grok_api_v2.GrokBuildBilling/GetGrokCreditsConfig";
// Empty gRPC-web request frame (flag 0 + length 0). Without it upstream returns
// grpc-status 13 "Missing request message." with a 0-byte body.
const GRPC_WEB_EMPTY_REQUEST_FRAME = Buffer.from([0, 0, 0, 0, 0]);

function buildGrokCliHeaders(accessToken, providerSpecificData = {}) {
  const psd = providerSpecificData || {};
  const headers = {
    Authorization: `Bearer ${accessToken}`,
    Accept: "application/json",
    "User-Agent": GROK_CLI_USER_AGENT,
    "x-xai-token-auth": "xai-grok-cli",
    "x-grok-client-identifier": GROK_CLI_CLIENT_IDENTIFIER,
    "x-grok-client-version": GROK_CLI_VERSION,
    "x-grok-client-mode": "headless",
  };
  const email = psd.email;
  const userId = psd.userId || psd.principalId;
  if (email) headers["x-email"] = email;
  if (userId) headers["x-userid"] = userId;
  return headers;
}

// Display only; upstream remains authoritative for access and quota enforcement.
function planFromAccessToken(accessToken) {
  try {
    const payload = JSON.parse(Buffer.from(accessToken.split(".")[1], "base64url"));
    return {
      0: "Free",
      1: "SuperGrok",
      2: "X Basic",
      3: "X Premium",
      4: "X Premium Plus",
      5: "SuperGrok Heavy",
      6: "SuperGrok Lite",
    }[payload.tier] || "";
  } catch {
    return "";
  }
}

function makeQuota({ used, total, resetAt, unlimited = false }) {
  const safeTotal = Math.max(0, toFiniteNumber(total, 0));
  const safeUsed = Math.max(0, toFiniteNumber(used, 0));
  // Do NOT set absolute `remaining` — QuotaTable's getRemainingPercentage treats
  // `remaining` as a 0–100 percentage (same trap as Qoder credits).
  if (unlimited || safeTotal === 0) {
    return {
      used: safeUsed,
      total: 0,
      remainingPercentage: unlimited ? 100 : 0,
      resetAt: resetAt || null,
      unlimited: true,
    };
  }
  const remaining = Math.max(0, safeTotal - safeUsed);
  const remainingPercentage = (remaining / safeTotal) * 100;
  return {
    used: safeUsed,
    total: safeTotal,
    remainingPercentage,
    resetAt: resetAt || null,
    unlimited: false,
  };
}

/**
 * Map billing JSON → normalized quotas object for the dashboard.
 * Returns { quotas, periodEnd, exhaustedHint } or empty quotas when nothing usable.
 */
// Rust port: rust/usage-services. The JS body is disabled; Rust errors propagate.
export function parseGrokCliBilling(billing, user = null) {
  return rustUsageServices.parseGrokCliBilling(billing, user);
}

/**
 * Live SuperGrok weekly pool via gRPC-web GetGrokCreditsConfig.
 * Fail-open: any network/auth/parse failure returns null.
 * @returns {{ percentUsed: number, resetAt: string|null } | null}
 */
export async function fetchGrokCliCreditsConfig(accessToken, proxyOptions = null) {
  if (!accessToken) return null;
  try {
    const res = await proxyAwareFetch(
      GRPC_CREDITS_URL,
      {
        method: "POST",
        headers: {
          Authorization: `Bearer ${accessToken}`,
          "Content-Type": "application/grpc-web+proto",
          "X-Grpc-Web": "1",
          Accept: "application/grpc-web+proto",
        },
        body: GRPC_WEB_EMPTY_REQUEST_FRAME,
      },
      proxyOptions,
    );
    if (!res?.ok) return null;
    const arrayBuffer = await res.arrayBuffer().catch(() => null);
    if (!arrayBuffer) return null;
    return decodeGrokCreditsFrame(Buffer.from(arrayBuffer));
  } catch {
    return null;
  }
}

function quotasFromGrpcCredits(decoded) {
  if (!decoded || !Number.isFinite(decoded.percentUsed)) return null;
  // Round for bar display (fixed32 ratio * 100 can be 34.999… for 0.35)
  const used = Math.round(Math.max(0, Math.min(100, decoded.percentUsed)));
  return {
    "Weekly SuperGrok": makeQuota({
      used,
      total: 100,
      resetAt: decoded.resetAt || null,
    }),
  };
}

/**
 * @param {string} accessToken
 * @param {object|null} providerSpecificData
 * @param {object|null} proxyOptions
 */
export async function getGrokCliUsage(accessToken, providerSpecificData = null, proxyOptions = null) {
  if (!accessToken) {
    return { message: "Grok CLI access token not available." };
  }

  const headers = buildGrokCliHeaders(accessToken, providerSpecificData);

  try {
    // Fetch billing + user profile in parallel (same pattern as official CLI startup)
    const [billingRes, userRes] = await Promise.all([
      proxyAwareFetch(
        BILLING_URL,
        { method: "GET", headers },
        proxyOptions,
      ),
      proxyAwareFetch(
        USER_URL,
        { method: "GET", headers },
        proxyOptions,
      ).catch(() => null),
    ]);

    if (billingRes.status === 401 || billingRes.status === 403) {
      return { message: "Grok CLI authentication expired. Please re-authorize." };
    }

    if (!billingRes.ok) {
      const errText = await billingRes.text().catch(() => "");
      const trimmed = errText ? `: ${errText.slice(0, 200)}` : "";
      return { message: `Grok CLI billing API error (${billingRes.status})${trimmed}` };
    }

    const billing = await billingRes.json().catch(() => null);
    if (!billing || typeof billing !== "object") {
      return { message: "Grok CLI billing response was not JSON." };
    }

    let user = null;
    if (userRes?.ok) {
      user = await userRes.json().catch(() => null);
    }

    const parsed = parseGrokCliBilling(billing, user);
    parsed.plan = planFromAccessToken(accessToken) || parsed.plan;

    if (!parsed.quotas || Object.keys(parsed.quotas).length === 0) {
      // Paid SuperGrok often returns cap=0 over REST but exposes the shared
      // weekly pool on GetGrokCreditsConfig — try that before giving up.
      const grpc = await fetchGrokCliCreditsConfig(accessToken, proxyOptions);
      const grpcQuotas = quotasFromGrpcCredits(grpc);
      if (grpcQuotas) {
        return {
          plan: parsed.plan,
          quotas: grpcQuotas,
        };
      }
      return {
        plan: parsed.plan,
        message: parsed.subscriptionAccess
          ? "Subscription access is active; Grok does not expose a numeric included quota."
          : "Grok Build connected, but no credit allotment was returned. Free promo may be exhausted.",
        quotas: {},
      };
    }

    // Dashboard hides QuotaTable whenever `message` is set, so only attach a
    // message when there are no quota rows to render. Depleted accounts keep
    // the 0% On-demand bar without a blocking message.
    return {
      plan: parsed.plan,
      quotas: parsed.quotas,
    };
  } catch (error) {
    return { message: `Grok CLI usage error: ${error.message}` };
  }
}
