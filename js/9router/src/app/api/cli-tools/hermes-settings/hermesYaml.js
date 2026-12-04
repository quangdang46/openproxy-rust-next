// Pure text helpers for editing Hermes `config.yaml` / `.env` in place.
// Kept out of route.js so they are unit-testable (tests/unit/hermes-yaml.test.js).
//
// Hermes YAML shapes (see https://hermes-agent.nousresearch.com/docs/user-guide/configuration):
//   model:                      # top-level mapping block (children indented)
//     provider: "custom"
//     default: "provider/model"
//   model: ""                   # fresh install ships this scalar sentinel ("not configured")
//   delegation: { ... }         # top-level, subagent model
//   auxiliary: { <task>: { provider, model, base_url, api_key } }
//
// Ported to Rust (rust/hermes-settings): every exported helper below delegates
// to the native module; only the regex constants stay JS-side (they document
// the on-disk shapes and are part of the module surface).

import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
import rustHermesSettings from "../../../../../rust-runtime/hermes-settings.js"

const {
  auxRoleRe: rustAuxRoleRe,
  buildModelBlock: rustBuildModelBlock,
  buildDelegationBlock: rustBuildDelegationBlock,
  buildAuxRoleBlock: rustBuildAuxRoleBlock,
  parseModelBlock: rustParseModelBlock,
  upsertModelBlock: rustUpsertModelBlock,
  upsertDelegationBlock: rustUpsertDelegationBlock,
  removeDelegationBlock: rustRemoveDelegationBlock,
  upsertAuxRole: rustUpsertAuxRole,
  removeAuxRole: rustRemoveAuxRole,
  parseAuxRoles: rustParseAuxRoles,
  parseDelegationBlock: rustParseDelegationBlock,
  removeModelBlock: rustRemoveModelBlock,
  upsertEnvVar: rustUpsertEnvVar,
  removeEnvVar: rustRemoveEnvVar,
  has9RouterConfig: rustHas9RouterConfig,
  isCustomBlock: rustIsCustomBlock,
  parseSttBlock: rustParseSttBlock,
  is9RouterStt: rustIs9RouterStt,
  buildSttBlock: rustBuildSttBlock,
  upsertStt9Router: rustUpsertStt9Router,
  removeStt9Router: rustRemoveStt9Router,
} = rustHermesSettings;

// The JSON-path exports surface Rust errors as `Error` with a "TypeError: …"
// reason; restore the original exception type (same mapping as index.cjs).
const JS_ERRORS = /^(TypeError|RangeError|SyntaxError|ReferenceError|URIError|EvalError): ([\s\S]*)$/;
const ERROR_CTORS = { TypeError, RangeError, SyntaxError, ReferenceError, URIError, EvalError };
function rustCall(fn, ...args) {
  try {
    return fn(...args);
  } catch (e) {
    const m = JS_ERRORS.exec(e?.message ?? "");
    if (m) throw new ERROR_CTORS[m[1]](m[2]);
    throw e;
  }
}

// Top-level "model:" mapping block — key on its own line, indented children.
// NOTE: does NOT match the scalar sentinel `model: ""` (no newline right after `model:`).
export const MODEL_BLOCK_RE = /^model:[ \t]*\r?\n((?:[ \t]+.*\r?\n?|[ \t]*\r?\n)*)/m;
// Single-line form: `model: ""`, `model: ''`, `model:` at EOF. Anchored without indent so
// only the top-level key matches (`model_aliases:` never does — `:` must follow "model").
export const MODEL_SCALAR_RE = /^model:[ \t]*[^\r\n]*\r?\n?/m;
// Match top-level "delegation:" block (until next non-indented, non-empty line)
export const DELEGATION_BLOCK_RE = /^delegation:[ \t]*\r?\n((?:[ \t]+.*\r?\n?|[ \t]*\r?\n)*)/m;
// "auxiliary:" block; children are 2-space-indented role keys with 4+-space fields
export const AUX_BLOCK_RE = /^auxiliary:[ \t]*\r?\n((?:(?:[ \t]+.*\r?\n?)|(?:[ \t]*\r?\n))*)/m;

// Rust returns the pattern as a `{"$regexp": "/source/flags"}` marker (index.cjs has
// no `$regexp` revive); restore the real RegExp the JS original produced.
export const auxRoleRe = (role) => {
  const marker = rustCall(rustAuxRoleRe, role);
  const s = marker?.$regexp;
  if (typeof s !== "string") return marker;
  const lastSlash = s.lastIndexOf("/");
  return new RegExp(s.slice(1, lastSlash), s.slice(lastSlash + 1));
};

export const buildModelBlock = (model, baseUrl) => rustCall(rustBuildModelBlock, model, baseUrl);

export const buildDelegationBlock = (model, baseUrl) => rustCall(rustBuildDelegationBlock, model, baseUrl);

export const buildAuxRoleBlock = (role, model, baseUrl) => rustCall(rustBuildAuxRoleBlock, role, model, baseUrl);

// Parse current model block back to fields (best-effort, simple key:value).
// Returns null when there is no mapping block — i.e. unset or the `model: ""` sentinel.
export const parseModelBlock = (yaml) => rustCall(rustParseModelBlock, yaml);

export const upsertModelBlock = (yaml, newBlock) => rustCall(rustUpsertModelBlock, yaml, newBlock);

export const upsertDelegationBlock = (yaml, newBlock) => rustCall(rustUpsertDelegationBlock, yaml, newBlock);

export const removeDelegationBlock = (yaml) => rustCall(rustRemoveDelegationBlock, yaml);

export const upsertAuxRole = (yaml, role, roleBlock) => rustCall(rustUpsertAuxRole, yaml, role, roleBlock);

export const removeAuxRole = (yaml, role) => rustCall(rustRemoveAuxRole, yaml, role);

// role -> { model, provider, base_url } for every entry under "auxiliary:"
export const parseAuxRoles = (yaml) => rustCall(rustParseAuxRoles, yaml);

export const parseDelegationBlock = (yaml) => rustCall(rustParseDelegationBlock, yaml);

export const removeModelBlock = (yaml) => rustCall(rustRemoveModelBlock, yaml);

// .env helpers — upsert/remove single KEY=VALUE line
export const upsertEnvVar = (envText, key, value) => rustCall(rustUpsertEnvVar, envText, key, value);

export const removeEnvVar = (envText, key) => rustCall(rustRemoveEnvVar, envText, key);

// Detect 9router by base_url containing localhost/127.0.0.1 or matching tunnel URL
export const has9RouterConfig = (modelCfg) => rustCall(rustHas9RouterConfig, modelCfg);

// A block 9router wrote (provider "custom") regardless of endpoint — covers tunnel URLs,
// so reset/bulk logic can find them even when base_url is not localhost.
export const isCustomBlock = (cfg) => rustCall(rustIsCustomBlock, cfg);

// ── stt: audio transcription via 9router ─────────────────────────────────────────────
// Hermes runs voice messages / audio attachments through `stt.provider`; the "openai"
// backend is OpenAI-SDK-shaped and honours stt.openai.base_url + stt.openai.api_key as
// endpoint overrides (tools/transcription_cloud.py `_direct_openai_credentials`), and
// load_config() expands the ${OPENAI_API_KEY} reference from the profile's .env. Pointing
// it at 9router's /v1/audio/transcriptions routes every transcription through the proxy:
//
//   stt:
//     enabled: true
//     provider: "openai"
//     openai:
//       model: "groq/whisper-large-v3"   # provider-qualified — 9router routes on it
//       base_url: "http://127.0.0.1:20128/v1"
//       api_key: ${OPENAI_API_KEY}

// Top-level "stt:" block — same capture shape as delegation. Children are 2-space
// indented; the "openai" sub-block carries 4-space fields.
export const STT_BLOCK_RE = /^stt:[ \t]*\r?\n((?:[ \t]+.*\r?\n?|[ \t]*\r?\n)*)/m;

// Current stt wiring back to fields (best-effort, simple key:value). Returns null when
// there is no top-level stt block. `model`/`base_url`/`api_key` read the "openai" sub-block
// — the backend our override targets; sibling settings (language, local, ...) are ignored.
export const parseSttBlock = (yaml) => rustCall(rustParseSttBlock, yaml);

// The stt wiring this card wrote: openai backend + the profile key reference. The api_key
// reference is the fingerprint — a user's own OpenAI audio setup keeps their own key (or
// none), while ours always points at the OPENAI_API_KEY line we upsert in .env. base_url
// may be a tunnel URL, so no localhost test here (same reasoning as isCustomBlock).
export const is9RouterStt = (cfg) => rustCall(rustIs9RouterStt, cfg);

export const buildSttBlock = (model, baseUrl) => rustCall(rustBuildSttBlock, model, baseUrl);

// Write the 9router STT wiring, preserving every sibling setting the user already has
// (language, local model, echo_transcripts, ...). Upserts the openai backend keys only.
export const upsertStt9Router = (yaml, model, baseUrl) => rustCall(rustUpsertStt9Router, yaml, model, baseUrl);

// Drop only the keys the wiring above writes — enabled (only when true, the default),
// provider (only when "openai") and the openai model/base_url/api_key trio. Anything the
// user owns (language, local, an explicit provider choice) survives. Returns to Hermes'
// STT autodetect ladder rather than remembering a pre-existing provider: the original
// api_key line was already replaced by the upsert, so there is nothing to restore.
export const removeStt9Router = (yaml) => rustCall(rustRemoveStt9Router, yaml);
