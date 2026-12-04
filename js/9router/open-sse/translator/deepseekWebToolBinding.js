// Nonce binding, schema validation and malformed-envelope detection for DeepSeek Web tool
// calls. Split from deepseekWebTools.js so the parser stays small;
// deepseekWebTools.js re-exports the public detectors.

import Ajv2020 from "ajv/dist/2020.js";
import { createRequire } from "node:module";

import {
  getToolNonce,
  parseLooseJsonObject,
} from "./webTools.js";

const require = createRequire(import.meta.url);
const rustDeepseekWebToolBinding = require("../../../../rust/deepseek-web-tool-binding/index.cjs");

const ajv = new Ajv2020({ strict: false, allErrors: false, validateFormats: false });
const toolValidatorCache = new WeakMap();

// Rust port: rust/deepseek-web-tool-binding. The JS bodies are disabled;
// Rust errors propagate (index.cjs restores TypeError/RangeError/etc.).
export function asRecord(...args) {
  return rustDeepseekWebToolBinding.asRecord(...args);
}

function requestedToolDefinition(requestedTools, name) {
  if (!Array.isArray(requestedTools)) return null;
  return requestedTools.find((tool) => tool?.function?.name === name) ?? null;
}

export function validateToolArguments(requestedTools, name, args) {
  const definition = requestedToolDefinition(requestedTools, name);
  if (!definition) return false;
  const schema = definition.function?.parameters;
  if (schema === undefined) return true;
  if ((typeof schema !== "object" || schema === null) && typeof schema !== "boolean") return false;

  let validators = toolValidatorCache.get(requestedTools);
  if (!validators) {
    validators = new Map();
    toolValidatorCache.set(requestedTools, validators);
  }
  let validate = validators.get(name);
  if (validate === undefined) {
    try {
      validate = ajv.compile(schema);
    } catch {
      validate = null;
    }
    validators.set(name, validate);
  }
  return validate ? validate(args) === true : false;
}

/**
 * Binding-aware finaliser for the shared tag/DSML path.
 *
 * `finalizeParsedToolCalls` holds every call to the full nonce + schema contract, which is correct
 * for the shapes this fork parses but rejects upstream's nameless `<tool>`/`<parameter>` shape that
 * carries no JSON body to bind. This variant applies the full contract only to calls whose
 * ARGUMENTS carry `_nonce`, and leaves the rest to upstream's own policy. Note the canonical
 * `<tool>{"name",…,"_nonce"}</tool>` envelope puts `_nonce` at the envelope top level: the shared
 * webTools parser checks it there (only when present) and strips it, so those calls reach this
 * function without `_nonce` and are NOT schema-validated.
 */
export function finalizeBoundCalls(rawText, parsed, requestedTools) {
  if (!parsed.toolCalls) return parsed;
  const nonce = getToolNonce(requestedTools);
  const cleaned = [];
  for (const call of parsed.toolCalls) {
    const args = parseLooseJsonObject(call.function.arguments);
    if (!args) return { content: rawText, toolCalls: null };
    if (!("_nonce" in args)) {
      cleaned.push(call);
      continue;
    }
    if (args._nonce !== nonce) return { content: rawText, toolCalls: null };
    const { _nonce: _boundNonce, ...rest } = args;
    if (!validateToolArguments(requestedTools, call.function.name, rest)) {
      return { content: rawText, toolCalls: null };
    }
    cleaned.push({ ...call, function: { ...call.function, arguments: JSON.stringify(rest) } });
  }
  return { content: parsed.content, toolCalls: cleaned };
}

export function finalizeParsedToolCalls(rawText, parsed, requestedTools) {
  if (!parsed.toolCalls) return parsed;
  const nonce = getToolNonce(requestedTools);
  const cleaned = [];

  for (const call of parsed.toolCalls) {
    const args = parseLooseJsonObject(call.function.arguments);
    if (!args) return { content: rawText, toolCalls: null };
    const nestedNonce = args._nonce;
    if (nestedNonce !== undefined && nestedNonce !== nonce) {
      return { content: rawText, toolCalls: null };
    }
    const { _nonce: _boundNonce, ...cleanArgs } = args;
    if (!validateToolArguments(requestedTools, call.function.name, cleanArgs)) {
      return { content: rawText, toolCalls: null };
    }
    cleaned.push({
      ...call,
      function: { ...call.function, arguments: JSON.stringify(cleanArgs) },
    });
  }

  return { content: parsed.content, toolCalls: cleaned };
}

export function hasMalformedDeepSeekToolMarkup(...args) {
  return rustDeepseekWebToolBinding.hasMalformedDeepSeekToolMarkup(...args);
}

/** True only for output shapes that express tool intent but failed safe parsing. */
export function hasMalformedDeepSeekToolIntent(...args) {
  return rustDeepseekWebToolBinding.hasMalformedDeepSeekToolIntent(...args);
}
