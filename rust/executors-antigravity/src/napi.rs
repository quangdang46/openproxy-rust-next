//! NAPI bindings for the five oracle exports, preserved verbatim from
//! the rust-anything scaffold for the `napi-compat` transition feature.
//! Regenerate-era code — do not extend; scheduled for deletion with
//! the feature (see `Cargo.toml`).

use napi_derive::napi;

use js_bridge::js;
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

/// `sanitizeFunctionName`.
#[napi(js_name = "sanitizeFunctionName")]
pub fn sanitize_function_name(name: String) -> napi::Result<String> {
    run(move || {
        let name = js_bridge::js::from_json(&name)?;
        let out = crate::port::sanitize_function_name(name)?;
        js_bridge::js::to_json(&out)
    })
}

/// `stripBlacklisted`.
#[napi(js_name = "stripBlacklisted")]
pub fn strip_blacklisted(obj: String) -> napi::Result<String> {
    run(move || {
        let obj = js_bridge::js::from_json(&obj)?;
        let out = crate::port::strip_blacklisted(obj)?;
        js_bridge::js::to_json(&out)
    })
}

/// `isImageModel`.
#[napi(js_name = "isImageModel")]
pub fn is_image_model(model: String) -> napi::Result<String> {
    run(move || {
        let model = js_bridge::js::from_json(&model)?;
        let out = crate::port::is_image_model(model)?;
        js_bridge::js::to_json(&out)
    })
}

/// `parseImageConfig`.
#[napi(js_name = "parseImageConfig")]
pub fn parse_image_config(model: String) -> napi::Result<String> {
    run(move || {
        let model = js_bridge::js::from_json(&model)?;
        let out = crate::port::parse_image_config(model)?;
        js_bridge::js::to_json(&out)
    })
}

/// `uuidFromSeed`.
#[napi(js_name = "uuidFromSeed")]
pub fn uuid_from_seed(seed: String) -> napi::Result<String> {
    run(move || {
        let seed = js_bridge::js::from_json(&seed)?;
        let out = crate::port::uuid_from_seed(seed)?;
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

static S_SANITIZE_FUNCTION_NAME_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_SANITIZE_FUNCTION_NAME_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `sanitizeFunctionName` over the binary wire.
#[napi(js_name = "sanitizeFunctionNameWire")]
pub fn sanitize_function_name_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let name: serde_json::Value = js_bridge::wire::read_value(r, &S_SANITIZE_FUNCTION_NAME_0)?;
        let out = &crate::port::sanitize_function_name(name)?;
        js_bridge::wire::write_value(w, out, &S_SANITIZE_FUNCTION_NAME_OUT)?;
        Ok(())
    })
}

static S_STRIP_BLACKLISTED_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_STRIP_BLACKLISTED_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `stripBlacklisted` over the binary wire.
#[napi(js_name = "stripBlacklistedWire")]
pub fn strip_blacklisted_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let obj: serde_json::Value = js_bridge::wire::read_value(r, &S_STRIP_BLACKLISTED_0)?;
        let out = &crate::port::strip_blacklisted(obj)?;
        js_bridge::wire::write_value(w, out, &S_STRIP_BLACKLISTED_OUT)?;
        Ok(())
    })
}

static S_IS_IMAGE_MODEL_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_IS_IMAGE_MODEL_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `isImageModel` over the binary wire.
#[napi(js_name = "isImageModelWire")]
pub fn is_image_model_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let model: serde_json::Value = js_bridge::wire::read_value(r, &S_IS_IMAGE_MODEL_0)?;
        let out = &crate::port::is_image_model(model)?;
        js_bridge::wire::write_value(w, out, &S_IS_IMAGE_MODEL_OUT)?;
        Ok(())
    })
}

static S_PARSE_IMAGE_CONFIG_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_PARSE_IMAGE_CONFIG_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `parseImageConfig` over the binary wire.
#[napi(js_name = "parseImageConfigWire")]
pub fn parse_image_config_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let model: serde_json::Value = js_bridge::wire::read_value(r, &S_PARSE_IMAGE_CONFIG_0)?;
        let out = &crate::port::parse_image_config(model)?;
        js_bridge::wire::write_value(w, out, &S_PARSE_IMAGE_CONFIG_OUT)?;
        Ok(())
    })
}

static S_UUID_FROM_SEED_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_UUID_FROM_SEED_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `uuidFromSeed` over the binary wire.
#[napi(js_name = "uuidFromSeedWire")]
pub fn uuid_from_seed_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let seed: serde_json::Value = js_bridge::wire::read_value(r, &S_UUID_FROM_SEED_0)?;
        let out = &crate::port::uuid_from_seed(seed)?;
        js_bridge::wire::write_value(w, out, &S_UUID_FROM_SEED_OUT)?;
        Ok(())
    })
}
