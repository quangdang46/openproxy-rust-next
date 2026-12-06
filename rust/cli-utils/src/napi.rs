//! JS bindings for `src/cli/utils/`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod port;
#[allow(unused_imports)]
use serde_json::Value;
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

#[allow(dead_code)]
async fn run_async<T>(f: impl std::future::Future<Output = Result<T, String>>) -> napi::Result<T> {
    use futures::FutureExt as _;
    match std::panic::AssertUnwindSafe(f).catch_unwind().await {
        Ok(result) => result.map_err(napi::Error::from_reason),
        Err(payload) => Err(napi::Error::from_reason(format!(
            "Rust panic: {}",
            panic_message(&*payload)
        ))),
    }
}

/// `copyToClipboard`.
#[napi(js_name = "copyToClipboard")]
pub fn copy_to_clipboard(_text: String) -> napi::Result<bool> {
    run(move || {
        let out = port::copy_to_clipboard(_text)?;
        Ok(out)
    })
}

/// `comboModelId`.
#[napi(js_name = "comboModelId")]
pub fn combo_model_id(model: String) -> napi::Result<String> {
    run(move || {
        let model = js_bridge::js::from_json(&model)?;
        let out = port::combo_model_id(model)?;
        js_bridge::js::to_json(&out)
    })
}

/// `showBox`.
#[napi(js_name = "showBox")]
pub fn show_box(title: String, content: String, width: Option<f64>) -> napi::Result<String> {
    run(move || {
        let mut stdout = String::new();
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::show_box(title, content, width, &mut stdout) {
                Ok(_) => (js_bridge::js::undefined(), None),
                Err(e) => (js_bridge::js::undefined(), Some(e)),
            };
        let after = serde_json::Map::new();
        js_bridge::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": stdout }),
        )
    })
}

/// `showMenu`.
#[napi(js_name = "showMenu")]
pub fn show_menu(
    title: String,
    items: Vec<String>,
    footer: Option<String>,
) -> napi::Result<String> {
    run(move || {
        let mut stdout = String::new();
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::show_menu(title, items, footer, &mut stdout) {
                Ok(_) => (js_bridge::js::undefined(), None),
                Err(e) => (js_bridge::js::undefined(), Some(e)),
            };
        let after = serde_json::Map::new();
        js_bridge::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": stdout }),
        )
    })
}

/// `showTable`.
#[napi(js_name = "showTable")]
pub fn show_table(headers: Vec<String>, rows: String) -> napi::Result<String> {
    run(move || {
        let rows: serde_json::Value = js_bridge::js::from_json(&rows)?;
        let mut stdout = String::new();
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::show_table(headers, rows, &mut stdout) {
                Ok(out) => (serde_json::to_value(&out).map_err(|e| e.to_string())?, None),
                Err(e) => (js_bridge::js::undefined(), Some(e)),
            };
        let after = serde_json::Map::new();
        js_bridge::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": stdout }),
        )
    })
}

/// `showStatus`.
#[napi(js_name = "showStatus")]
pub fn show_status(message: String, r#type: Option<String>) -> napi::Result<String> {
    run(move || {
        let mut stdout = String::new();
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::show_status(message, r#type, &mut stdout) {
                Ok(_) => (js_bridge::js::undefined(), None),
                Err(e) => (js_bridge::js::undefined(), Some(e)),
            };
        let after = serde_json::Map::new();
        js_bridge::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": stdout }),
        )
    })
}

/// `showHeader`.
#[napi(js_name = "showHeader")]
pub fn show_header(title: String, subtitle: String) -> napi::Result<String> {
    run(move || {
        let mut stdout = String::new();
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::show_header(title, subtitle, &mut stdout) {
                Ok(_) => (js_bridge::js::undefined(), None),
                Err(e) => (js_bridge::js::undefined(), Some(e)),
            };
        let after = serde_json::Map::new();
        js_bridge::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": stdout }),
        )
    })
}

/// `getEndpoint`.
#[napi(js_name = "getEndpoint")]
pub async fn get_endpoint(_port: f64) -> napi::Result<String> {
    run_async(async move {
        let out = port::get_endpoint(_port).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `getEndpointColored`.
#[napi(js_name = "getEndpointColored")]
pub async fn get_endpoint_colored(_port: f64) -> napi::Result<String> {
    run_async(async move {
        let out = port::get_endpoint_colored(_port).await?;
        Ok(out)
    })
    .await
}

/// `truncate`.
#[napi(js_name = "truncate")]
pub fn truncate(text: String, max_length: f64) -> napi::Result<String> {
    run(move || {
        let out = port::truncate(text, max_length)?;
        Ok(out)
    })
}

/// `maskKey`.
#[napi(js_name = "maskKey")]
pub fn mask_key(key: String) -> napi::Result<String> {
    run(move || {
        let units = port::mask_key(key)?;
        // The JSON path cannot carry lone surrogates; the wire path (`maskKeyWire`)
        // is the one recordings exercise for string inputs.
        Ok(String::from_utf16(&units).unwrap_or_else(|_| String::from_utf16_lossy(&units)))
    })
}

/// `formatDate`.
#[napi(js_name = "formatDate")]
pub fn format_date(date: String) -> napi::Result<String> {
    run(move || {
        let date = js_bridge::js::from_json(&date)?;
        let out = port::format_date(date)?;
        Ok(out)
    })
}

/// `formatNumber`.
#[napi(js_name = "formatNumber")]
pub fn format_number(num: f64) -> napi::Result<String> {
    run(move || {
        let out = port::format_number(num)?;
        Ok(out)
    })
}

/// `formatBytes`.
#[napi(js_name = "formatBytes")]
pub fn format_bytes(bytes: f64) -> napi::Result<String> {
    run(move || {
        let out = port::format_bytes(bytes)?;
        Ok(out)
    })
}

/// `getRelativeTime`.
#[napi(js_name = "getRelativeTime")]
pub fn get_relative_time(date: String) -> napi::Result<String> {
    run(move || {
        let date = js_bridge::js::from_json(&date)?;
        let out = port::get_relative_time(date)?;
        Ok(out)
    })
}

/// `prompt`.
#[napi(js_name = "prompt")]
pub async fn prompt(_question: String) -> napi::Result<String> {
    run_async(async move {
        let _question = js_bridge::js::from_json(&_question)?;
        let out = port::prompt(_question).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `select`.
#[napi(js_name = "select")]
pub async fn select(_question: String, _options: String, _stdout: String) -> napi::Result<String> {
    run_async(async move {
        let _question = js_bridge::js::from_json(&_question)?;
        let _options = js_bridge::js::from_json(&_options)?;
        let mut _stdout = _stdout;
        let (ret, error): (serde_json::Value, Option<String>) = match port::select(_question, _options, &mut _stdout).await {
            Ok(out) => (serde_json::to_value(&out).map_err(|e| e.to_string())?, None),
            Err(e) => (js_bridge::js::undefined(), Some(e)),
        };
        let mut after = serde_json::Map::new();
        after.insert("2".to_string(), serde_json::to_value(&_stdout).map_err(|e| e.to_string())?);
        js_bridge::js::to_json(&serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": String::new() }))
    })
    .await
}

/// `confirm`.
#[napi(js_name = "confirm")]
pub async fn confirm(_question: String, _stdout: String) -> napi::Result<String> {
    run_async(async move {
        let _question = js_bridge::js::from_json(&_question)?;
        let mut _stdout = _stdout;
        let (ret, error): (serde_json::Value, Option<String>) = match port::confirm(_question, &mut _stdout).await {
            Ok(out) => (serde_json::to_value(&out).map_err(|e| e.to_string())?, None),
            Err(e) => (js_bridge::js::undefined(), Some(e)),
        };
        let mut after = serde_json::Map::new();
        after.insert("1".to_string(), serde_json::to_value(&_stdout).map_err(|e| e.to_string())?);
        js_bridge::js::to_json(&serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": String::new() }))
    })
    .await
}

/// `pause`.
#[napi(js_name = "pause")]
pub async fn pause(_message: Option<String>) -> napi::Result<String> {
    run_async(async move {
        let out = port::pause(_message).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `selectMenu`.
#[napi(js_name = "selectMenu")]
pub async fn select_menu(
    _title: String,
    _items: String,
    _default_index: Option<f64>,
    _subtitle: Option<String>,
    _header_content: Option<String>,
    _breadcrumb: String,
    _stdout: String,
) -> napi::Result<String> {
    run_async(async move {
        let _title = js_bridge::js::from_json(&_title)?;
        let _items = js_bridge::js::from_json(&_items)?;
        let _breadcrumb = js_bridge::js::from_json(&_breadcrumb)?;
        let mut _stdout = _stdout;
        let (ret, error): (serde_json::Value, Option<String>) = match port::select_menu(_title, _items, _default_index, _subtitle, _header_content, _breadcrumb, &mut _stdout).await {
            Ok(out) => (serde_json::to_value(&out).map_err(|e| e.to_string())?, None),
            Err(e) => (js_bridge::js::undefined(), Some(e)),
        };
        let mut after = serde_json::Map::new();
        after.insert("6".to_string(), serde_json::to_value(&_stdout).map_err(|e| e.to_string())?);
        js_bridge::js::to_json(&serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": String::new() }))
    })
    .await
}

/// `getPidFilePath`.
#[napi(js_name = "getPidFilePath")]
pub fn get_pid_file_path(data_dir: String) -> napi::Result<String> {
    run(move || {
        let data_dir = js_bridge::js::from_json(&data_dir)?;
        let out = port::get_pid_file_path(data_dir)?;
        js_bridge::js::to_json(&out)
    })
}

/// `readPidRecord`.
#[napi(js_name = "readPidRecord")]
pub fn read_pid_record(_file: String) -> napi::Result<String> {
    run(move || {
        let _file = js_bridge::js::from_json(&_file)?;
        let out = port::read_pid_record(_file)?;
        js_bridge::js::to_json(&out)
    })
}

/// `isPidAlive`.
#[napi(js_name = "isPidAlive")]
pub fn is_pid_alive(_pid: String, _arg1: String) -> napi::Result<String> {
    run(move || {
        let _pid = js_bridge::js::from_json(&_pid)?;
        let _arg1 = js_bridge::js::from_json(&_arg1)?;
        let out = port::is_pid_alive(_pid, _arg1)?;
        js_bridge::js::to_json(&out)
    })
}

/// `processMatchesExe`.
#[napi(js_name = "processMatchesExe")]
pub fn process_matches_exe(_pid: String, _exe: String) -> napi::Result<String> {
    run(move || {
        let _pid = js_bridge::js::from_json(&_pid)?;
        let _exe = js_bridge::js::from_json(&_exe)?;
        let out = port::process_matches_exe(_pid, _exe)?;
        js_bridge::js::to_json(&out)
    })
}

/// `stopRecordedInstance`.
#[napi(js_name = "stopRecordedInstance")]
pub fn stop_recorded_instance(_record: String, _arg1: String) -> napi::Result<String> {
    run(move || {
        let _record = js_bridge::js::from_json(&_record)?;
        let _arg1 = js_bridge::js::from_json(&_arg1)?;
        let out = port::stop_recorded_instance(_record, _arg1)?;
        js_bridge::js::to_json(&out)
    })
}

/// `isPortInUse`.
#[napi(js_name = "isPortInUse")]
pub fn is_port_in_use(
    _port: String,
    _host: Option<String>,
    _timeout_ms: String,
) -> napi::Result<String> {
    run(move || {
        let _port = js_bridge::js::from_json(&_port)?;
        let _timeout_ms = js_bridge::js::from_json(&_timeout_ms)?;
        let out = port::is_port_in_use(_port, _host, _timeout_ms)?;
        js_bridge::js::to_json(&out)
    })
}

/// `waitForPortFree`.
#[napi(js_name = "waitForPortFree")]
pub fn wait_for_port_free(_port: String, _opts: String) -> napi::Result<String> {
    run(move || {
        let _port = js_bridge::js::from_json(&_port)?;
        let _opts = js_bridge::js::from_json(&_opts)?;
        let out = port::wait_for_port_free(_port, _opts)?;
        js_bridge::js::to_json(&out)
    })
}

/// `waitForPidsExit`.
#[napi(js_name = "waitForPidsExit")]
pub fn wait_for_pids_exit(_pids: String, _arg1: String) -> napi::Result<String> {
    run(move || {
        let _pids = js_bridge::js::from_json(&_pids)?;
        let _arg1 = js_bridge::js::from_json(&_arg1)?;
        let out = port::wait_for_pids_exit(_pids, _arg1)?;
        js_bridge::js::to_json(&out)
    })
}

/// `selectModelFromList`.
#[napi(js_name = "selectModelFromList")]
pub async fn select_model_from_list(
    _title: String,
    _current_value: Option<String>,
    _options: String,
    _stdout: String,
) -> napi::Result<String> {
    run_async(async move {
        let _options = js_bridge::js::from_json(&_options)?;
        let mut _stdout = _stdout;
        let (ret, error): (serde_json::Value, Option<String>) = match port::select_model_from_list(_title, _current_value, _options, &mut _stdout).await {
            Ok(out) => (match &out { Some(v) => serde_json::to_value(v).map_err(|e| e.to_string())?, None => js_bridge::js::undefined() }, None),
            Err(e) => (js_bridge::js::undefined(), Some(e)),
        };
        let mut after = serde_json::Map::new();
        after.insert("3".to_string(), serde_json::to_value(&_stdout).map_err(|e| e.to_string())?);
        js_bridge::js::to_json(&serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": String::new() }))
    })
    .await
}

/// `getAvailableModelsGrouped`.
#[napi(js_name = "getAvailableModelsGrouped")]
pub async fn get_available_models_grouped() -> napi::Result<String> {
    run_async(async move {
        let out = port::get_available_models_grouped().await?;
        js_bridge::js::to_json(&out)
    })
    .await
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
    mut len: napi::bindgen_prelude::Uint32Array,
) {
    WIRE.with(|w| {
        let mut w = w.borrow_mut();
        if let Some((_, _, old)) = w.as_mut() {
            // SAFETY: the call is synchronous; JS does not touch `wLen` until it returns.
            let old = unsafe { old.as_mut() };
            if let Some(owner) = old.get_mut(1) {
                *owner = 0;
            }
        }
        // SAFETY: the call is synchronous; JS does not touch `wLen` until it returns.
        if let Some(owner) = unsafe { len.as_mut() }.get_mut(1) {
            *owner = 1;
        }
        *w = Some((input, output, len));
    });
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

static S_COMBO_MODEL_ID_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_COMBO_MODEL_ID_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `comboModelId` over the binary wire.
#[napi(js_name = "comboModelIdWire")]
pub fn combo_model_id_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let model: serde_json::Value = js_bridge::wire::read_value(r, &S_COMBO_MODEL_ID_0)?;
        let out = &port::combo_model_id(model)?;
        js_bridge::wire::write_value(w, out, &S_COMBO_MODEL_ID_OUT)?;
        Ok(())
    })
}

/// `truncate` over the binary wire.
#[napi(js_name = "truncateWire")]
pub fn truncate_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let text: String = r.string16()?;
        let max_length: f64 = r.f64()?;
        let out = &port::truncate(text, max_length)?;
        w.string16(out);
        Ok(())
    })
}

/// `maskKey` over the binary wire.
#[napi(js_name = "maskKeyWire")]
pub fn mask_key_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let key: String = r.string16()?;
        let out = port::mask_key(key)?;
        w.units(&out);
        Ok(())
    })
}

static S_FORMAT_DATE_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `formatDate` over the binary wire.
#[napi(js_name = "formatDateWire")]
pub fn format_date_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let date: serde_json::Value = js_bridge::wire::read_value(r, &S_FORMAT_DATE_0)?;
        let out = &port::format_date(date)?;
        w.string16(out);
        Ok(())
    })
}

/// `formatNumber` over the binary wire.
#[napi(js_name = "formatNumberWire")]
pub fn format_number_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let num: f64 = r.f64()?;
        let out = &port::format_number(num)?;
        w.string16(out);
        Ok(())
    })
}

/// `formatBytes` over the binary wire.
#[napi(js_name = "formatBytesWire")]
pub fn format_bytes_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let bytes: f64 = r.f64()?;
        let out = &port::format_bytes(bytes)?;
        w.string16(out);
        Ok(())
    })
}

static S_GET_RELATIVE_TIME_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `getRelativeTime` over the binary wire.
#[napi(js_name = "getRelativeTimeWire")]
pub fn get_relative_time_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let date: serde_json::Value = js_bridge::wire::read_value(r, &S_GET_RELATIVE_TIME_0)?;
        let out = &port::get_relative_time(date)?;
        w.string16(out);
        Ok(())
    })
}

static S_GET_PID_FILE_PATH_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_GET_PID_FILE_PATH_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `getPidFilePath` over the binary wire.
#[napi(js_name = "getPidFilePathWire")]
pub fn get_pid_file_path_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let data_dir: serde_json::Value = js_bridge::wire::read_value(r, &S_GET_PID_FILE_PATH_0)?;
        let out = &port::get_pid_file_path(data_dir)?;
        js_bridge::wire::write_value(w, out, &S_GET_PID_FILE_PATH_OUT)?;
        Ok(())
    })
}
