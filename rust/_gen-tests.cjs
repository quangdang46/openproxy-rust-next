const fs = require('fs');
const path = require('path');
const ROOT = __dirname;

const HEADER = `//! Replay the rust-anything recorded corpus (\`cases.jsonl\`
//! generated against the JS original) through the typed API.
//!
//! \`port::\` is the JS-semantics engine and honors wire markers
//! (\`$undefined\`, \`$num\`, \`$utf16\`, \`$bytes\`, …) exactly like the
//! recorded original, so args pass through the \`&Value\` boundary
//! verbatim. Missing trailing args are padded with the JS \`undefined\`
//! marker (\`js::undefined()\`). A case with \`ok\` must produce an equal
//! result; a case with \`error\` must produce \`Err\` carrying the
//! recorded message (the port prefixes JS-style errors —
//! \`TypeError: …\` — while the recording stores the bare
//! \`Error.message\`).

`;

const jsErrFn = `/// Strip a leading \`<Name>Error: \` prefix — the port emits
/// \`"TypeError: Cannot read …"\` while the recording stores the JS
/// \`Error.message\` (\`"Cannot read …"\`).
fn js_error_message(e: &str) -> &str {
    if let Some((head, tail)) = e.split_once(": ")
        && head.ends_with("Error")
    {
        return tail;
    }
    e
}

`;

const CMP = `
        if let Some(expected_err) = case.get("error").and_then(Value::as_str) {
            match actual {
                Err(e) if js_error_message(&e) == expected_err => {}
                Err(e) => mismatches.push(format!(
                    "fn={fn_name} args={args:?}: expected error {expected_err:?}, got Err({e:?})"
                )),
                Ok(v) => mismatches.push(format!(
                    "fn={fn_name} args={args:?}: expected error {expected_err:?}, got Ok({v})"
                )),
            }
        } else {
            let expected = case.get("ok").cloned().unwrap_or(Value::Null);
            match actual {
                Ok(v) if v == expected => {}
                Ok(v) => mismatches.push(format!(
                    "fn={fn_name} args={args:?}: expected {expected}, got {v}"
                )),
                Err(e) => mismatches.push(format!(
                    "fn={fn_name} args={args:?}: expected {expected}, got Err({e})"
                )),
            }
        }
        ran += 1;`;

function valueCase(crateName, fnName, rustName, argc) {
  const callArgs = Array.from({ length: argc }, (_, i) => `&a[${i}]`).join(', ');
  return `            "${fnName}" => {
                let a: Vec<Value> = (0..${argc})
                    .map(|i| args.get(i).cloned().unwrap_or_else(${crateName}::js::undefined))
                    .collect();
                let actual = ${rustName}(${callArgs});
                ${CMP}
            }`;
}

function valueRecorded(crateName, fns) {
  const arms = fns.map(f => valueCase(crateName, f.js, f.rust, f.argc)).join('\n');
  const imports = fns.map(f => f.rust).join(', ');
  return HEADER +
    `use ${crateName}::{${imports}};\nuse serde_json::Value;\n\nconst CASES: &str = include_str!("../cases.jsonl");\n\n` +
    jsErrFn + `
#[test]
fn recorded_cases_match() {
    let mut total = 0usize;
    let mut ran = 0usize;
    let mut skipped = 0usize;
    let mut mismatches = Vec::new();

    for line in CASES.lines() {
        if line.trim().is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("cases.jsonl is valid JSON");
        let args = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let fn_name = case.get("fn").and_then(Value::as_str).unwrap_or("");
        match fn_name {
${arms}
            other => {
                skipped += 1;
                eprintln!("unknown fn {other}");
            }
        }
    }

    eprintln!("recorded cases: {total} total, {ran} replayed, {skipped} skipped");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(10)].join("\\n")
    );
    assert!(ran > 0, "no recorded cases replayed");
}
`;
}

const snake = s => s.replace(/[A-Z]/g, m => '_' + m.toLowerCase());
const crates = {};

crates['executors-commandcode'] = valueRecorded('executors_commandcode', [
  { js: 'parseCommandCodeError', rust: 'parse_command_code_error', argc: 1 },
]);

const ARITY = {
  'openai-responses-request': { 'openaiResponsesToOpenAIRequest': 5, 'openaiToOpenAIResponsesRequest': 5 },
  'openai-responses-response': { 'openaiToOpenAIResponsesResponse': 2, 'openaiResponsesToOpenAIResponse': 3 },
  'openai-to-antigravity': { 'openaiToAntigravityResponse': 3 },
  'openai-to-claude-request': { 'openaiToClaudeRequest': 4, 'openaiToClaudeRequestForAntigravity': 4 },
  'openai-to-claude-response': { 'openaiToClaudeResponse': 3 },
  'openai-to-commandcode': { 'openaiToCommandCodeRequest': 5 },
  'openai-to-cursor-request': { 'openaiToCursorRequest': 4 },
  'openai-to-gemini-request': { 'openaiToGeminiRequest': 5, 'openaiToGeminiCLIRequest': 5, 'openaiToAntigravityRequest': 5 },
  'openai-to-kiro-request': { 'openaiToKiroRequest': 5 },
  'openai-to-ollama': { 'openaiToOllamaRequest': 3 },
};

for (const [c, arities] of Object.entries(ARITY)) {
  const crateName = c.replace(/-/g, '_');
  const fns = Object.keys(arities).map(js => ({ js, rust: snake(js), argc: arities[js] }));
  crates[c] = valueRecorded(crateName, fns);
}

for (const [c, content] of Object.entries(crates)) {
  fs.mkdirSync(path.join(ROOT, c, 'tests'), { recursive: true });
  fs.writeFileSync(path.join(ROOT, c, 'tests', 'recorded.rs'), content);
  console.log('wrote', c);
}
