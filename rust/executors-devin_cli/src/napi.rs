//! NAPI bindings for `open-sse/executors/devin-cli.js`, preserved verbatim
//! from the rust-anything scaffold for the `napi-compat` transition feature.
//! Regenerate-era code — do not extend; scheduled for deletion with the
//! feature (see `Cargo.toml`).

use napi_derive::napi;

use crate::port;
use js_bridge::wire;

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unknown panic".into())
}

#[allow(dead_code)]
fn run<T>(f: impl FnOnce() -> Result<T, String>) -> napi::Result<T> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(result) => result.map_err(napi::Error::from_reason),
        Err(payload) => Err(napi::Error::from_reason(format!(
            "Rust panic: {}",
            panic_message(&*payload)
        ))),
    }
}

/// `rpc`.
#[napi(js_name = "rpc")]
pub fn rpc(method: String, params: String, id: String) -> napi::Result<String> {
    run(move || {
        let method = js_bridge::js::from_json(&method)?;
        let params = js_bridge::js::from_json(&params)?;
        let id = js_bridge::js::from_json(&id)?;
        let out = port::rpc(method, params, id)?;
        js_bridge::js::to_json(&out)
    })
}

/// `toMcpToolName`.
#[napi(js_name = "toMcpToolName")]
pub fn to_mcp_tool_name(name: String) -> napi::Result<String> {
    run(move || {
        let name = js_bridge::js::from_json(&name)?;
        let out = port::to_mcp_tool_name(name)?;
        js_bridge::js::to_json(&out)
    })
}

/// `fromMcpToolName`.
#[napi(js_name = "fromMcpToolName")]
pub fn from_mcp_tool_name(name: String) -> napi::Result<String> {
    run(move || {
        let name = js_bridge::js::from_json(&name)?;
        let out = port::from_mcp_tool_name(name)?;
        js_bridge::js::to_json(&out)
    })
}

/// `extractClientToolResults`.
#[napi(js_name = "extractClientToolResults")]
pub fn extract_client_tool_results(messages: String) -> napi::Result<String> {
    run(move || {
        let messages = js_bridge::js::from_json(&messages)?;
        let out = port::extract_client_tool_results(messages)?;
        js_bridge::js::to_json(&out)
    })
}

/// `buildPromptText`.
#[napi(js_name = "buildPromptText")]
pub fn build_prompt_text(messages: String) -> napi::Result<String> {
    run(move || {
        let messages = js_bridge::js::from_json(&messages)?;
        let out = port::build_prompt_text(messages)?;
        js_bridge::js::to_json(&out)
    })
}

/// `extractResultText`.
#[napi(js_name = "extractResultText")]
pub fn extract_result_text(result: String) -> napi::Result<String> {
    run(move || {
        let result = js_bridge::js::from_json(&result)?;
        let out = port::extract_result_text(result)?;
        js_bridge::js::to_json(&out)
    })
}

// ---- the binary wire ------------------------------------------------------------------------

type WireBuffers = (
    napi::bindgen_prelude::Uint8Array,
    napi::bindgen_prelude::Uint8Array,
    napi::bindgen_prelude::Uint32Array,
);

thread_local! {
    static WIRE: std::cell::RefCell<Option<WireBuffers>> = const { std::cell::RefCell::new(None) };
    static PENDING: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
    static SCRATCH: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Registers the argument, result and argument-length buffers `index.cjs` uses.
#[napi(js_name = "rustAnythingWireInit")]
pub fn rust_anything_wire_init(
    input: napi::bindgen_prelude::Uint8Array,
    output: napi::bindgen_prelude::Uint8Array,
    len: napi::bindgen_prelude::Uint32Array,
) {
    WIRE.with(|w| *w.borrow_mut() = Some((input, output, len)));
}

/// Copies a result that did not fit into the (now larger) result buffer.
#[napi(js_name = "rustAnythingWireFlush")]
pub fn rust_anything_wire_flush() -> f64 {
    let bytes = PENDING.with(|p| std::mem::take(&mut *p.borrow_mut()));
    WIRE.with(|w| {
        let mut w = w.borrow_mut();
        let Some((_, output, _)) = w.as_mut() else {
            return -1.0;
        };
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = bytes.len().min(out.len());
        out[..n].copy_from_slice(&bytes[..n]);
        n as f64
    })
}

/// Reads the argument bytes (`wLen[0]` of them), runs `f`, and writes its result; a negative
/// return is the size of a result that did not fit, kept for `rustAnythingWireFlush`.
fn wire_io(
    f: impl FnOnce(&mut js_bridge::wire::Reader, &mut js_bridge::wire::Writer) -> Result<(), String>,
) -> napi::Result<f64> {
    WIRE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some((input, output, len)) = guard.as_mut() else {
            return Err(napi::Error::from_reason(
                "rust-anything: the wire buffers are not registered",
            ));
        };
        let len = (len.first().copied().unwrap_or(0) as usize).min(input.len());
        let mut w = js_bridge::wire::Writer(SCRATCH.with(|s| std::mem::take(&mut *s.borrow_mut())));
        w.0.clear();
        let result = run(|| f(&mut js_bridge::wire::Reader::new(&input[..len]), &mut w));
        let keep = |w: js_bridge::wire::Writer| SCRATCH.with(|s| *s.borrow_mut() = w.0);
        match result {
            // A result of another shape than the TS type: JS runs the call through JSON.
            Err(e) if e.reason.starts_with(js_bridge::wire::MISMATCH) => {
                keep(w);
                return Ok(f64::NAN);
            }
            Err(e) => {
                keep(w);
                let mut m = js_bridge::wire::Writer::default();
                m.string16(&e.reason);
                // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
                let out = unsafe { output.as_mut() };
                if m.0.len() > out.len() {
                    return Err(e);
                }
                out[..m.0.len()].copy_from_slice(&m.0);
                return Ok(f64::INFINITY);
            }
            Ok(()) => {}
        }
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = w.0.len();
        if n > out.len() {
            PENDING.with(|p| *p.borrow_mut() = w.0);
            return Ok(-(n as f64));
        }
        out[..n].copy_from_slice(&w.0);
        keep(w);
        Ok(n as f64)
    })
}

static S_RPC_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_RPC_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_RPC_2: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_RPC_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `rpc` over the binary wire.
#[napi(js_name = "rpcWire")]
pub fn rpc_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let method: serde_json::Value = js_bridge::wire::read_value(r, &S_RPC_0)?;
        let params: serde_json::Value = js_bridge::wire::read_value(r, &S_RPC_1)?;
        let id: serde_json::Value = js_bridge::wire::read_value(r, &S_RPC_2)?;
        let out = &port::rpc(method, params, id)?;
        js_bridge::wire::write_value(w, out, &S_RPC_OUT)?;
        Ok(())
    })
}

static S_TO_MCP_TOOL_NAME_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_TO_MCP_TOOL_NAME_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `toMcpToolName` over the binary wire.
#[napi(js_name = "toMcpToolNameWire")]
pub fn to_mcp_tool_name_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let name: serde_json::Value = js_bridge::wire::read_value(r, &S_TO_MCP_TOOL_NAME_0)?;
        let out = &port::to_mcp_tool_name(name)?;
        js_bridge::wire::write_value(w, out, &S_TO_MCP_TOOL_NAME_OUT)?;
        Ok(())
    })
}

static S_FROM_MCP_TOOL_NAME_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_FROM_MCP_TOOL_NAME_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `fromMcpToolName` over the binary wire.
#[napi(js_name = "fromMcpToolNameWire")]
pub fn from_mcp_tool_name_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let name: serde_json::Value = js_bridge::wire::read_value(r, &S_FROM_MCP_TOOL_NAME_0)?;
        let out = &port::from_mcp_tool_name(name)?;
        js_bridge::wire::write_value(w, out, &S_FROM_MCP_TOOL_NAME_OUT)?;
        Ok(())
    })
}

static S_EXTRACT_CLIENT_TOOL_RESULTS_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_EXTRACT_CLIENT_TOOL_RESULTS_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `extractClientToolResults` over the binary wire.
#[napi(js_name = "extractClientToolResultsWire")]
pub fn extract_client_tool_results_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let messages: serde_json::Value = js_bridge::wire::read_value(r, &S_EXTRACT_CLIENT_TOOL_RESULTS_0)?;
        let out = &port::extract_client_tool_results(messages)?;
        js_bridge::wire::write_value(w, out, &S_EXTRACT_CLIENT_TOOL_RESULTS_OUT)?;
        Ok(())
    })
}

static S_BUILD_PROMPT_TEXT_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_BUILD_PROMPT_TEXT_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `buildPromptText` over the binary wire.
#[napi(js_name = "buildPromptTextWire")]
pub fn build_prompt_text_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let messages: serde_json::Value = js_bridge::wire::read_value(r, &S_BUILD_PROMPT_TEXT_0)?;
        let out = &port::build_prompt_text(messages)?;
        js_bridge::wire::write_value(w, out, &S_BUILD_PROMPT_TEXT_OUT)?;
        Ok(())
    })
}

static S_EXTRACT_RESULT_TEXT_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_EXTRACT_RESULT_TEXT_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `extractResultText` over the binary wire.
#[napi(js_name = "extractResultTextWire")]
pub fn extract_result_text_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let result: serde_json::Value = js_bridge::wire::read_value(r, &S_EXTRACT_RESULT_TEXT_0)?;
        let out = &port::extract_result_text(result)?;
        js_bridge::wire::write_value(w, out, &S_EXTRACT_RESULT_TEXT_OUT)?;
        Ok(())
    })
}
