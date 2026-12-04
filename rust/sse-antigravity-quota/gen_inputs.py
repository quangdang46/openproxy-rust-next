import json
cases = []
def fam(m): cases.append({"fn": "getAntigravityModelFamily", "args": [m]})
def quota(q, m): cases.append({"fn": "getAntigravityModelQuota", "args": [q, m]})

U = {"$undefined": True}
# --- family ---
for m in ["claude-sonnet-4-5", "Claude-Opus-4", "openai/gpt-5.2", "gpt-4o", "claude", "GPT", "o3-mini",
          "gemini-3-pro", "antigravity/gemini-2.5-flash", "gemini-2.5-image", "gemini-image-pro",
          "gemini_argon", "google/gemini-argon-high", "gemini-pro-argon", "gemini", "Gemini",
          "gemini-3.8-flash-image", "llama-3", "", "  ", "a/b/c", "UPPER/Claude-X", "日本語", "claude (extra)",
          None, 0, False, True, 42, 3.14, ["x"], {"a": 1}, U, {"$num": "NaN"}, {"$bigint": "5"}]:
    fam(m)

# --- quota: guards ---
quota(None, "gemini-3-pro"); quota({"a": 1}, None); quota({"a": 1}, ""); quota({"a": 1}, 0); quota({"a": 1}, False)
quota([], "gemini-3-pro"); quota("str", "gemini-3-pro"); quota(5, "gemini-3-pro")
quota({}, "nonexistent-model"); quota({}, 12345); quota({}, "")

# --- direct entry / valid path ---
q = {"gemini-3-pro": {"remainingPercentage": 42, "resetAt": "2030-01-01T00:00:00Z", "used": 100, "total": 200, "displayName": "Gemini 3 Pro"}}
quota(q, "gemini-3-pro")
quota(q, "antigravity/gemini-3-pro")
quota(q, "gemini-3-pro (high)")
quota(q, "gemini-3-pro (high)   ")
quota(q, "prefix/gemini-3-pro (tier) tail")
q2 = {"gemini-3-pro": {"remainingPercentage": 0, "resetAt": "2030-06-01T00:00:00.000Z", "used": 950, "total": 1000}}
quota(q2, "gemini-3-pro")
q3 = {"gemini-3-pro": {"remainingPercentage": 0, "used": 5}}
quota(q3, "gemini-3-pro")
q4 = {"gemini-3-pro": {"remainingPercentage": 0, "resetAt": "2020-01-01T00:00:00Z"}}
quota(q4, "gemini-3-pro")

# tier aliases
quota({"gemini-4-argon": {"remainingPercentage": 3}, "gemini-4-argon-high": {"remainingPercentage": 0, "resetAt": "2030-01-01T00:00:00Z"}}, "gemini-4-argon")
quota({"claude-sonnet-5-5-high": {"remainingPercentage": 0, "resetAt": "2030-03-03T00:00:00Z"}}, "claude-sonnet-5-5")
quota({"claude-opus-5-5-high": {"remainingPercentage": 0}}, "claude-opus-5-5")
quota({"gemini-3.8-flash-medium": {"remainingPercentage": 0, "resetAt": "2030-01-01"}}, "gemini-3.8-flash")
quota({"gemini-3.7-flash-medium": {"remainingPercentage": 11}}, "gemini-3.7-flash")
quota({"gemini-3.6-flash-medium": {"remainingPercentage": 0, "resetAt": "garbage"}}, "gemini-3.6-flash")

# --- family buckets ---
quota({"claude_gpt_session": {"remainingPercentage": 0, "resetAt": "2030-02-02T00:00:00Z", "displayName": "Claude Session"},
       "claude_gpt_weekly": {"remainingPercentage": 30}}, "claude-sonnet-5")
quota({"claude_gpt_session": {"remainingPercentage": 0, "resetAt": "2030-02-02T00:00:00Z"},
       "claude_gpt_weekly": {"remainingPercentage": 0, "resetAt": "2031-01-01T00:00:00Z"}}, "gpt-5.1")
quota({"gemini_argon_session": {"remainingPercentage": 0, "resetAt": "2030-01-01T00:00:00Z"},
       "gemini_argon_weekly": {"remainingPercentage": 50},
       "gemini_session": {"remainingPercentage": 1}}, "gemini-4-argon-x")
quota({"gemini_session": {"remainingPercentage": 0, "resetAt": "2030-07-07T00:00:00Z"},
       "gemini_weekly": {"remainingPercentage": 80}}, "gemini_argon")
quota({"gemini_argon_session": {"remainingPercentage": 25}, "gemini_session": {"remainingPercentage": 0, "resetAt": "2030-01-01T00:00:00Z"}}, "gemini-argon-pro")
quota({"gemini_argon_weekly": {"remainingPercentage": 0, "resetAt": "2030-01-01T00:00:00Z"}, "gemini_weekly": {"remainingPercentage": 5}}, "gemini-argon")
quota({"gemini_session": {"remainingPercentage": 0, "resetAt": "2030-08-08T00:00:00Z"}, "gemini_weekly": {"remainingPercentage": 0, "resetAt": "2029-01-01T00:00:00Z"}}, "gemini-3.5-pro")
quota({"gemini-3.5-pro": {"remainingPercentage": 90}, "gemini_session": {"remainingPercentage": 0, "resetAt": "2030-01-01T00:00:00Z"}}, "gemini-3.5-pro")
quota({"claude_gpt_session": {"remainingPercentage": 0, "resetAt": "2030-01-01T00:00:00Z"}}, "llama-3")

# --- type edge cases ---
quota({"gemini-3-pro": {"remainingPercentage": "0", "resetAt": "2030-01-01T00:00:00Z"}}, "gemini-3-pro")
quota({"gemini-3-pro": {"remainingPercentage": {"$num": "NaN"}, "resetAt": "2030-01-01T00:00:00Z"}}, "gemini-3-pro")
quota({"gemini-3-pro": {"remainingPercentage": {"$num": "-5"}, "resetAt": "2030-01-01T00:00:00Z"}}, "gemini-3-pro")
quota({"gemini-3-pro": {"remainingPercentage": -2}}, U)
quota({"gemini-3-pro": {"remainingPercentage": 0, "resetAt": 1893456000000}}, "gemini-3-pro")
quota({"gemini-3-pro": {"remainingPercentage": 0, "resetAt": "01/02/2030"}}, "gemini-3-pro")
quota({"gemini-3-pro": {"remainingPercentage": 0, "resetAt": {"$bigint": "1893456000000"}}}, "gemini-3-pro")
quota({"gemini-3-pro": {"remainingPercentage": 0, "resetAt": True}}, "gemini-3-pro")
quota([{"remainingPercentage": 0, "resetAt": "2030-01-01T00:00:00Z"}], "0")
quota([{"remainingPercentage": 7}], "length")
quota({"gemini-3-pro": {"remainingPercentage": 0, "resetAt": "2030-01-01T00:00:00Z", "extra": {"nested": [1, 2]}, "resetMs": 999}}, "gemini-3-pro")
quota({"gemini-3-pro": {"remainingPercentage": 0, "resetAt": U}}, "gemini-3-pro")
quota({"gemini-3-pro": {"remainingPercentage": 0, "resetAt": "2030-01-01T00:00:00Z", "displayName": ""}}, "gemini-3-pro")
quota({"gemini-3-pro": {"remainingPercentage": 0, "resetAt": "2030-01-01T00:00:00Z", "displayName": U}}, "gemini-3-pro")
quota({"gemini-3-pro": {"remainingPercentage": 0, "resetAt": "2030-01-01T00:00:00Z", "used": 0, "total": False}}, "gemini-3-pro")
quota({"gemini-3-pro": {"remainingPercentage": 0, "resetAt": "2030-01-01T00:00:00Z", "used": None, "total": None}}, "gemini-3-pro")

# --- cleanModel variants ---
quota({"gemini-3-pro": {"remainingPercentage": 50}}, "(gemini-3-pro)")
quota({"gemini-3-pro": {"remainingPercentage": 50}}, "x(gemini-3-pro)")
quota({"a(b)c": {"remainingPercentage": 50}}, "a(b)c")
quota({"a(b)c": {"remainingPercentage": 50}}, "a(b)c(d)")
quota({"ab": {"remainingPercentage": 50}}, "ab()")
quota({"ab ": {"remainingPercentage": 50}}, "ab (x)  ")
quota({"gemini-3-pro": {"remainingPercentage": 1}}, "Ｇemini-3-pro")
quota({"café-model": {"remainingPercentage": 0, "resetAt": "2030-01-01T00:00:00Z"}}, "café-model")
quota({"gemini-3-pro": {"remainingPercentage": 0, "resetAt": "2030-01-01T00:00:00Z"}}, "prov/gemini-3-pro/extra")
quota({"gemini_session": {"remainingPercentage": 4}}, "prov/gemini-3-pro/extra")

# --- ordering ---
quota({"gemini-3-pro": {"remainingPercentage": 5, "tag": "first"}, "gemini_session": {"remainingPercentage": 5, "tag": "second"}}, "gemini-3-pro")
quota({"gemini-3-pro": {"remainingPercentage": 9}, "gemini-3-pro-high": {"remainingPercentage": 1}, "gemini_session": {"remainingPercentage": 2}, "gemini_weekly": {"remainingPercentage": 3}}, "gemini-3-pro")

with open("inputs.jsonl", "w", encoding="utf-8") as f:
    for c in cases:
        f.write(json.dumps(c, ensure_ascii=False) + "\n")
print(len(cases))
