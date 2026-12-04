/**
 * Zed usage — GET https://cloud.zed.dev/client/users/me
 * Auth: Authorization: {user_id} {access_token}
 *
 * Quota rows are derived from plan.usage (edit_predictions, optional model_requests)
 * and subscription_period.ended_at for billing-cycle reset.
 */

import { fetchZedAuthenticatedUser } from "../../shared/zedAuth.js";
import { parseResetTime, toFiniteNumber } from "./shared.js";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustUsageServices = require("../../../../../rust/usage-services/index.cjs");

/** Map plan_v3 ids to dashboard labels (CodexBar-compatible). */
// Rust port: rust/usage-services. The JS body is disabled; Rust errors propagate.
export function formatZedPlanLabel(rawPlan) {
  return rustUsageServices.formatZedPlanLabel(rawPlan);
}

/**
 * Parse Zed UsageLimit JSON: "unlimited", a number, or { limited: N }.
 */
// Rust port: rust/usage-services. The JS body is disabled; Rust errors propagate.
export function parseZedUsageLimit(limit) {
  return rustUsageServices.parseZedUsageLimit(limit);
}

/** limit `{ limited: 0 }` on Pro/Student means token billing, not a 0-cap request quota. */
// Rust port: rust/usage-services. The JS body is disabled; Rust errors propagate.
export function isZedTokenBillingModelRequestsLimit(limitRaw) {
  return rustUsageServices.isZedTokenBillingModelRequestsLimit(limitRaw);
}

function makeZedQuotaRow(name, usedRaw, limitRaw, resetAt = null) {
  const used = Math.max(0, toFiniteNumber(usedRaw, 0));
  const limitInfo = parseZedUsageLimit(limitRaw);

  if (limitInfo.unlimited) {
    return {
      used,
      total: 0,
      remainingPercentage: 100,
      resetAt: resetAt || null,
      unlimited: true,
    };
  }

  const total = limitInfo.total;
  if (total <= 0) {
    return {
      used,
      total: 0,
      remainingPercentage: 0,
      resetAt: resetAt || null,
      unlimited: false,
    };
  }

  const clampedUsed = Math.min(used, total);
  const remaining = Math.max(0, total - clampedUsed);
  return {
    used: clampedUsed,
    total,
    remainingPercentage: (remaining / total) * 100,
    resetAt: resetAt || null,
    unlimited: false,
  };
}

function usageBucketLimit(bucket) {
  if (!bucket || typeof bucket !== "object") return null;
  if (bucket.limit != null) return bucket.limit;
  return bucket;
}

/**
 * Map /client/users/me JSON → { plan, quotas, message } for the dashboard.
 */
// Rust port: rust/usage-services. The JS body is disabled; Rust errors propagate.
export function parseZedAuthenticatedUserUsage(userInfo) {
  return rustUsageServices.parseZedAuthenticatedUserUsage(userInfo);
}

/**
 * @param {string|null|undefined} accessToken
 * @param {object|null|undefined} providerSpecificData
 * @param {object|null|undefined} proxyOptions
 */
export async function getZedUsage(
  accessToken = null,
  providerSpecificData = {},
  proxyOptions = null,
) {
  const psd = providerSpecificData || {};
  const userId = psd.userId;

  if (!accessToken || typeof accessToken !== "string" || !accessToken.trim()) {
    return { message: "Zed access token not available. Re-connect Zed to view quota." };
  }
  if (!userId) {
    return { message: "Zed credential is missing user id. Re-connect Zed to view quota." };
  }

  const credentials = {
    accessToken: accessToken.trim(),
    providerSpecificData: psd,
  };

  try {
    const userInfo = await fetchZedAuthenticatedUser(credentials, { proxyOptions });
    return parseZedAuthenticatedUserUsage(userInfo);
  } catch (error) {
    const status = error?.status;
    if (status === 401 || status === 403) {
      return {
        message: "Zed authentication failed. Sign in again from the dashboard or Zed editor.",
      };
    }
    return { message: `Zed error: ${error.message || "Failed to fetch quota"}` };
  }
}
