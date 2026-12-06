//! NAPI bridge for `src/shared/utils/` — transition-only, compiled under
//! the `napi-compat` feature. Kept verbatim from the scaffold lib.rs so
//! `index.cjs` keeps working during the JS→Rust transition.

use napi_derive::napi;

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

/// `parseApiKey`.
#[napi(js_name = "parseApiKey")]
pub fn parse_api_key(api_key: String) -> napi::Result<String> {
    run(move || {
        let out = crate::port::parse_api_key(api_key)?;
        js_bridge::js::to_json(&out)
    })
}

/// `verifyApiKeyCrc`.
#[napi(js_name = "verifyApiKeyCrc")]
pub fn verify_api_key_crc(api_key: String) -> napi::Result<bool> {
    run(move || {
        let out = crate::port::verify_api_key_crc(api_key)?;
        Ok(out)
    })
}

/// `isNewFormatKey`.
#[napi(js_name = "isNewFormatKey")]
pub fn is_new_format_key(api_key: String) -> napi::Result<bool> {
    run(move || {
        let out = crate::port::is_new_format_key(api_key)?;
        Ok(out)
    })
}

/// `planBulkAdd`.
#[napi(js_name = "planBulkAdd")]
pub fn plan_bulk_add(
    lines: Vec<String>,
    existing_names: String,
    opts: String,
) -> napi::Result<String> {
    run(move || {
        let existing_names = js_bridge::js::from_json(&existing_names)?;
        let opts = js_bridge::js::from_json(&opts)?;
        let out = crate::port::plan_bulk_add(lines, existing_names, opts)?;
        js_bridge::js::to_json(&out)
    })
}

/// `cn`.
#[napi(js_name = "cn")]
pub fn cn(classes: String) -> napi::Result<String> {
    run(move || {
        let classes = js_bridge::js::from_json(&classes)?;
        let out = crate::port::cn(classes)?;
        js_bridge::js::to_json(&out)
    })
}

/// `getStatusVariant`.
#[napi(js_name = "getStatusVariant")]
pub fn get_status_variant(is_active: String, effective_status: String) -> napi::Result<String> {
    run(move || {
        let is_active = js_bridge::js::from_json(&is_active)?;
        let effective_status = js_bridge::js::from_json(&effective_status)?;
        let out = crate::port::get_status_variant(is_active, effective_status)?;
        js_bridge::js::to_json(&out)
    })
}

/// `getDeactivatedProviderIds`.
#[napi(js_name = "getDeactivatedProviderIds")]
pub fn get_deactivated_provider_ids(connections: String) -> napi::Result<String> {
    run(move || {
        let connections = js_bridge::js::from_json(&connections)?;
        let out = crate::port::get_deactivated_provider_ids(connections)?;
        js_bridge::js::to_json(&out)
    })
}

/// `getErrorCode`.
#[napi(js_name = "getErrorCode")]
pub fn get_error_code(last_error: String) -> napi::Result<Option<String>> {
    run(move || {
        let out = crate::port::get_error_code(last_error)?;
        Ok(out)
    })
}

/// `normalizeAllowList`.
#[napi(js_name = "normalizeAllowList")]
pub fn normalize_allow_list(list: String) -> napi::Result<String> {
    run(move || {
        let list = js_bridge::js::from_json(&list)?;
        let out = crate::port::normalize_allow_list(list)?;
        js_bridge::js::to_json(&out)
    })
}

/// `keyAccessFromColumns`.
#[napi(js_name = "keyAccessFromColumns")]
pub fn key_access_from_columns(restricted_col: String, allow_col: String) -> napi::Result<String> {
    run(move || {
        let restricted_col = js_bridge::js::from_json(&restricted_col)?;
        let allow_col = js_bridge::js::from_json(&allow_col)?;
        let out = crate::port::key_access_from_columns(restricted_col, allow_col)?;
        js_bridge::js::to_json(&out)
    })
}

/// `keyAccessToColumns`.
#[napi(js_name = "keyAccessToColumns")]
pub fn key_access_to_columns(access: String) -> napi::Result<String> {
    run(move || {
        let access = js_bridge::js::from_json(&access)?;
        let out = crate::port::key_access_to_columns(access)?;
        js_bridge::js::to_json(&out)
    })
}

/// `validateKeyAccessInput`.
#[napi(js_name = "validateKeyAccessInput")]
pub fn validate_key_access_input(input: String) -> napi::Result<String> {
    run(move || {
        let input = js_bridge::js::from_json(&input)?;
        let out = crate::port::validate_key_access_input(input)?;
        js_bridge::js::to_json(&out)
    })
}

/// `applyQoderModelNames`.
#[napi(js_name = "applyQoderModelNames")]
pub fn apply_qoder_model_names(
    models: String,
    custom_models: String,
    provider_alias: String,
) -> napi::Result<String> {
    run(move || {
        let models = js_bridge::js::from_json(&models)?;
        let custom_models = js_bridge::js::from_json(&custom_models)?;
        let provider_alias = js_bridge::js::from_json(&provider_alias)?;
        let out = crate::port::apply_qoder_model_names(models, custom_models, provider_alias)?;
        js_bridge::js::to_json(&out)
    })
}

/// `getProviderCustomModelRows`.
#[napi(js_name = "getProviderCustomModelRows")]
pub fn get_provider_custom_model_rows(arg0: String) -> napi::Result<String> {
    run(move || {
        let arg0 = js_bridge::js::from_json(&arg0)?;
        let out = crate::port::get_provider_custom_model_rows(arg0)?;
        js_bridge::js::to_json(&out)
    })
}

/// `filterProxyPools`.
#[napi(js_name = "filterProxyPools")]
pub fn filter_proxy_pools(pools: String, status: String) -> napi::Result<String> {
    run(move || {
        let pools = js_bridge::js::from_json(&pools)?;
        let status = js_bridge::js::from_json(&status)?;
        let out = crate::port::filter_proxy_pools(pools, status)?;
        js_bridge::js::to_json(&out)
    })
}

/// `getVisibleProxyPoolSelection`.
#[napi(js_name = "getVisibleProxyPoolSelection")]
pub fn get_visible_proxy_pool_selection(
    pools: String,
    selected_ids: String,
) -> napi::Result<String> {
    run(move || {
        let pools = js_bridge::js::from_json(&pools)?;
        let selected_ids = js_bridge::js::from_json(&selected_ids)?;
        let out = crate::port::get_visible_proxy_pool_selection(pools, selected_ids)?;
        js_bridge::js::to_json(&out)
    })
}

/// `updateProxyPoolSelection`.
#[napi(js_name = "updateProxyPoolSelection")]
pub fn update_proxy_pool_selection(
    pools: String,
    selected_ids: String,
    arg2: String,
) -> napi::Result<String> {
    run(move || {
        let pools = js_bridge::js::from_json(&pools)?;
        let selected_ids = js_bridge::js::from_json(&selected_ids)?;
        let arg2 = js_bridge::js::from_json(&arg2)?;
        let out = crate::port::update_proxy_pool_selection(pools, selected_ids, arg2)?;
        js_bridge::js::to_json(&out)
    })
}

/// `collectModelValues`.
#[napi(js_name = "collectModelValues")]
pub fn collect_model_values(groups: String) -> napi::Result<String> {
    run(move || {
        let groups = js_bridge::js::from_json(&groups)?;
        let out = crate::port::collect_model_values(groups)?;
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
    f: impl FnOnce(&mut crate::wire::Reader, &mut crate::wire::Writer) -> Result<(), String>,
) -> napi::Result<f64> {
    WIRE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some((input, output, len)) = guard.as_mut() else {
            return Err(napi::Error::from_reason(
                "rust-anything: the wire buffers are not registered",
            ));
        };
        let len = (len.first().copied().unwrap_or(0) as usize).min(input.len());
        let mut w = crate::wire::Writer(SCRATCH.with(|s| std::mem::take(&mut *s.borrow_mut())));
        w.0.clear();
        let result = run(|| f(&mut crate::wire::Reader::new(&input[..len]), &mut w));
        let keep = |w: crate::wire::Writer| SCRATCH.with(|s| *s.borrow_mut() = w.0);
        match result {
            // A result of another shape than the TS type: JS runs the call through JSON.
            Err(e) if e.reason.starts_with(crate::wire::MISMATCH) => {
                keep(w);
                return Ok(f64::NAN);
            }
            Err(e) => {
                keep(w);
                let mut m = crate::wire::Writer::default();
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

static S_PARSE_API_KEY_OUT: crate::wire::Schema = crate::wire::Schema::OptJs(&crate::wire::Schema::Obj(&[
    ("machineId", crate::wire::Schema::Str16),
    ("keyId", crate::wire::Schema::Str16),
    ("isNewFormat", crate::wire::Schema::Bool),
]));

/// `parseApiKey` over the binary wire.
#[napi(js_name = "parseApiKeyWire")]
pub fn parse_api_key_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let api_key: String = r.string16()?;
        let out = &crate::port::parse_api_key(api_key)?;
        match out {
            Some(x0) => {
                w.tag(1);
                crate::wire::write_value(w, x0, S_PARSE_API_KEY_OUT.inner())?;
            }
            None => w.tag(2),
        }
        Ok(())
    })
}

/// `verifyApiKeyCrc` over the binary wire.
#[napi(js_name = "verifyApiKeyCrcWire")]
pub fn verify_api_key_crc_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let api_key: String = r.string16()?;
        let out = &crate::port::verify_api_key_crc(api_key)?;
        w.bool(*out);
        Ok(())
    })
}

/// `isNewFormatKey` over the binary wire.
#[napi(js_name = "isNewFormatKeyWire")]
pub fn is_new_format_key_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let api_key: String = r.string16()?;
        let out = &crate::port::is_new_format_key(api_key)?;
        w.bool(*out);
        Ok(())
    })
}

static S_PLAN_BULK_ADD_OUT: crate::wire::Schema = crate::wire::Schema::List(&crate::wire::Schema::Obj(&[
    ("name", crate::wire::Schema::Str16),
    ("apiKey", crate::wire::Schema::Str16),
    ("skipped", crate::wire::Schema::Bool),
    ("providerSpecificData", crate::wire::Schema::Dyn),
]));

/// `planBulkAdd` over the binary wire.
#[napi(js_name = "planBulkAddWire")]
pub fn plan_bulk_add_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let lines: Vec<String> = r.list(|r| r.string16())?;
        let existing_names: Option<serde_json::Value> = crate::wire::read_dyn_opt(r)?;
        let opts: serde_json::Value = crate::wire::read_dyn(r)?;
        let out = &crate::port::plan_bulk_add(lines, existing_names, opts)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            crate::wire::write_value(w, x0, S_PLAN_BULK_ADD_OUT.inner())?;
        }
        Ok(())
    })
}

static S_GET_STATUS_VARIANT_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_GET_STATUS_VARIANT_1: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_GET_STATUS_VARIANT_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `getStatusVariant` over the binary wire.
#[napi(js_name = "getStatusVariantWire")]
pub fn get_status_variant_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let is_active: serde_json::Value = crate::wire::read_value(r, &S_GET_STATUS_VARIANT_0)?;
        let effective_status: serde_json::Value = crate::wire::read_value(r, &S_GET_STATUS_VARIANT_1)?;
        let out = &crate::port::get_status_variant(is_active, effective_status)?;
        crate::wire::write_value(w, out, &S_GET_STATUS_VARIANT_OUT)?;
        Ok(())
    })
}

static S_GET_DEACTIVATED_PROVIDER_IDS_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_GET_DEACTIVATED_PROVIDER_IDS_OUT: crate::wire::Schema = crate::wire::Schema::List(&crate::wire::Schema::Str16);

/// `getDeactivatedProviderIds` over the binary wire.
#[napi(js_name = "getDeactivatedProviderIdsWire")]
pub fn get_deactivated_provider_ids_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let connections: serde_json::Value =
            crate::wire::read_value(r, &S_GET_DEACTIVATED_PROVIDER_IDS_0)?;
        let out = &crate::port::get_deactivated_provider_ids(connections)?;
        crate::wire::write_value(w, out, &S_GET_DEACTIVATED_PROVIDER_IDS_OUT)?;
        Ok(())
    })
}

/// `getErrorCode` over the binary wire.
#[napi(js_name = "getErrorCodeWire")]
pub fn get_error_code_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let last_error: String = r.string16()?;
        let out = &crate::port::get_error_code(last_error)?;
        match out {
            Some(x0) => {
                w.tag(1);
                w.string16(x0);
            }
            None => w.tag(2),
        }
        Ok(())
    })
}

static S_NORMALIZE_ALLOW_LIST_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_NORMALIZE_ALLOW_LIST_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `normalizeAllowList` over the binary wire.
#[napi(js_name = "normalizeAllowListWire")]
pub fn normalize_allow_list_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let list: serde_json::Value = crate::wire::read_value(r, &S_NORMALIZE_ALLOW_LIST_0)?;
        let out = &crate::port::normalize_allow_list(list)?;
        crate::wire::write_value(w, out, &S_NORMALIZE_ALLOW_LIST_OUT)?;
        Ok(())
    })
}

static S_KEY_ACCESS_FROM_COLUMNS_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_KEY_ACCESS_FROM_COLUMNS_1: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_KEY_ACCESS_FROM_COLUMNS_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `keyAccessFromColumns` over the binary wire.
#[napi(js_name = "keyAccessFromColumnsWire")]
pub fn key_access_from_columns_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let restricted_col: serde_json::Value = crate::wire::read_value(r, &S_KEY_ACCESS_FROM_COLUMNS_0)?;
        let allow_col: serde_json::Value = crate::wire::read_value(r, &S_KEY_ACCESS_FROM_COLUMNS_1)?;
        let out = &crate::port::key_access_from_columns(restricted_col, allow_col)?;
        crate::wire::write_value(w, out, &S_KEY_ACCESS_FROM_COLUMNS_OUT)?;
        Ok(())
    })
}

static S_KEY_ACCESS_TO_COLUMNS_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_KEY_ACCESS_TO_COLUMNS_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `keyAccessToColumns` over the binary wire.
#[napi(js_name = "keyAccessToColumnsWire")]
pub fn key_access_to_columns_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let access: serde_json::Value = crate::wire::read_value(r, &S_KEY_ACCESS_TO_COLUMNS_0)?;
        let out = &crate::port::key_access_to_columns(access)?;
        crate::wire::write_value(w, out, &S_KEY_ACCESS_TO_COLUMNS_OUT)?;
        Ok(())
    })
}

static S_VALIDATE_KEY_ACCESS_INPUT_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_VALIDATE_KEY_ACCESS_INPUT_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `validateKeyAccessInput` over the binary wire.
#[napi(js_name = "validateKeyAccessInputWire")]
pub fn validate_key_access_input_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let input: serde_json::Value = crate::wire::read_value(r, &S_VALIDATE_KEY_ACCESS_INPUT_0)?;
        let out = &crate::port::validate_key_access_input(input)?;
        crate::wire::write_value(w, out, &S_VALIDATE_KEY_ACCESS_INPUT_OUT)?;
        Ok(())
    })
}

static S_APPLY_QODER_MODEL_NAMES_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_APPLY_QODER_MODEL_NAMES_1: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_APPLY_QODER_MODEL_NAMES_2: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_APPLY_QODER_MODEL_NAMES_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `applyQoderModelNames` over the binary wire.
#[napi(js_name = "applyQoderModelNamesWire")]
pub fn apply_qoder_model_names_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let models: serde_json::Value = crate::wire::read_value(r, &S_APPLY_QODER_MODEL_NAMES_0)?;
        let custom_models: serde_json::Value = crate::wire::read_value(r, &S_APPLY_QODER_MODEL_NAMES_1)?;
        let provider_alias: serde_json::Value = crate::wire::read_value(r, &S_APPLY_QODER_MODEL_NAMES_2)?;
        let out = &crate::port::apply_qoder_model_names(models, custom_models, provider_alias)?;
        crate::wire::write_value(w, out, &S_APPLY_QODER_MODEL_NAMES_OUT)?;
        Ok(())
    })
}

static S_GET_PROVIDER_CUSTOM_MODEL_ROWS_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_GET_PROVIDER_CUSTOM_MODEL_ROWS_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `getProviderCustomModelRows` over the binary wire.
#[napi(js_name = "getProviderCustomModelRowsWire")]
pub fn get_provider_custom_model_rows_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let arg0: serde_json::Value = crate::wire::read_value(r, &S_GET_PROVIDER_CUSTOM_MODEL_ROWS_0)?;
        let out = &crate::port::get_provider_custom_model_rows(arg0)?;
        crate::wire::write_value(w, out, &S_GET_PROVIDER_CUSTOM_MODEL_ROWS_OUT)?;
        Ok(())
    })
}

static S_FILTER_PROXY_POOLS_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_FILTER_PROXY_POOLS_1: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_FILTER_PROXY_POOLS_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `filterProxyPools` over the binary wire.
#[napi(js_name = "filterProxyPoolsWire")]
pub fn filter_proxy_pools_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let pools: serde_json::Value = crate::wire::read_value(r, &S_FILTER_PROXY_POOLS_0)?;
        let status: serde_json::Value = crate::wire::read_value(r, &S_FILTER_PROXY_POOLS_1)?;
        let out = &crate::port::filter_proxy_pools(pools, status)?;
        crate::wire::write_value(w, out, &S_FILTER_PROXY_POOLS_OUT)?;
        Ok(())
    })
}

static S_GET_VISIBLE_PROXY_POOL_SELECTION_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_GET_VISIBLE_PROXY_POOL_SELECTION_1: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_GET_VISIBLE_PROXY_POOL_SELECTION_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `getVisibleProxyPoolSelection` over the binary wire.
#[napi(js_name = "getVisibleProxyPoolSelectionWire")]
pub fn get_visible_proxy_pool_selection_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let pools: serde_json::Value = crate::wire::read_value(r, &S_GET_VISIBLE_PROXY_POOL_SELECTION_0)?;
        let selected_ids: serde_json::Value =
            crate::wire::read_value(r, &S_GET_VISIBLE_PROXY_POOL_SELECTION_1)?;
        let out = &crate::port::get_visible_proxy_pool_selection(pools, selected_ids)?;
        crate::wire::write_value(w, out, &S_GET_VISIBLE_PROXY_POOL_SELECTION_OUT)?;
        Ok(())
    })
}

static S_UPDATE_PROXY_POOL_SELECTION_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_UPDATE_PROXY_POOL_SELECTION_1: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_UPDATE_PROXY_POOL_SELECTION_2: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_UPDATE_PROXY_POOL_SELECTION_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `updateProxyPoolSelection` over the binary wire.
#[napi(js_name = "updateProxyPoolSelectionWire")]
pub fn update_proxy_pool_selection_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let pools: serde_json::Value = crate::wire::read_value(r, &S_UPDATE_PROXY_POOL_SELECTION_0)?;
        let selected_ids: serde_json::Value =
            crate::wire::read_value(r, &S_UPDATE_PROXY_POOL_SELECTION_1)?;
        let arg2: serde_json::Value = crate::wire::read_value(r, &S_UPDATE_PROXY_POOL_SELECTION_2)?;
        let out = &crate::port::update_proxy_pool_selection(pools, selected_ids, arg2)?;
        crate::wire::write_value(w, out, &S_UPDATE_PROXY_POOL_SELECTION_OUT)?;
        Ok(())
    })
}

static S_COLLECT_MODEL_VALUES_0: crate::wire::Schema = crate::wire::Schema::Dyn;
static S_COLLECT_MODEL_VALUES_OUT: crate::wire::Schema = crate::wire::Schema::Dyn;

/// `collectModelValues` over the binary wire.
#[napi(js_name = "collectModelValuesWire")]
pub fn collect_model_values_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let groups: serde_json::Value = crate::wire::read_value(r, &S_COLLECT_MODEL_VALUES_0)?;
        let out = &crate::port::collect_model_values(groups)?;
        crate::wire::write_value(w, out, &S_COLLECT_MODEL_VALUES_OUT)?;
        Ok(())
    })
}
