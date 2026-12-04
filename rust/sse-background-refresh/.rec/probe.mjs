import { selectConnectionsNeedingRefresh } from "file:///C:/Users/dang.tran/Documents/Projects/openproxy-rust-next/js/9router/src/sse/services/backgroundTokenRefresh.js";
const now = 1_800_000_000_000;
const conn = { authType: "oauth", refreshToken: "rt", provider: "claude", expiresAt: now + 60_000 };
console.log(JSON.stringify(selectConnectionsNeedingRefresh([conn], now)));
console.log(JSON.stringify(selectConnectionsNeedingRefresh([conn])));
