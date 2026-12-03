//! JS bindings for `src/lib/headroom/`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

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

/// `findHeadroomBinary`.
#[napi(js_name = "findHeadroomBinary")]
pub fn find_headroom_binary() -> napi::Result<String> {
    run(move || {
        let out = port::find_headroom_binary()?;
        crate::js::to_json(&out)
    })
}

/// `findPython310`.
#[napi(js_name = "findPython310")]
pub fn find_python310() -> napi::Result<String> {
    run(move || {
        let out = port::find_python310()?;
        crate::js::to_json(&out)
    })
}

/// `probeProxyRunning`.
#[napi(js_name = "probeProxyRunning")]
pub async fn probe_proxy_running(url: String) -> napi::Result<String> {
    run_async(async move {
        let url = crate::js::from_json(&url)?;
        let out = port::probe_proxy_running(url).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `isLoopbackHeadroomUrl`.
#[napi(js_name = "isLoopbackHeadroomUrl")]
pub fn is_loopback_headroom_url(url: String) -> napi::Result<String> {
    run(move || {
        let url = crate::js::from_json(&url)?;
        let out = port::is_loopback_headroom_url(url)?;
        crate::js::to_json(&out)
    })
}

/// `getHeadroomStatus`.
#[napi(js_name = "getHeadroomStatus")]
pub async fn get_headroom_status(url: String) -> napi::Result<String> {
    run_async(async move {
        let url = crate::js::from_json(&url)?;
        let out = port::get_headroom_status(url).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `getInstalledHeadroomExtras`.
#[napi(js_name = "getInstalledHeadroomExtras")]
pub fn get_installed_headroom_extras(python: String) -> napi::Result<String> {
    run(move || {
        let python = crate::js::from_json(&python)?;
        let out = port::get_installed_headroom_extras(python)?;
        crate::js::to_json(&out)
    })
}

/// `isPidAlive`.
#[napi(js_name = "isPidAlive")]
pub fn is_pid_alive(pid: String) -> napi::Result<String> {
    run(move || {
        let pid = crate::js::from_json(&pid)?;
        let out = port::is_pid_alive(pid)?;
        crate::js::to_json(&out)
    })
}

/// `getManagedPid`.
#[napi(js_name = "getManagedPid")]
pub fn get_managed_pid() -> napi::Result<String> {
    run(move || {
        let out = port::get_managed_pid()?;
        crate::js::to_json(&out)
    })
}

/// `startHeadroomProxy`.
#[napi(js_name = "startHeadroomProxy")]
pub async fn start_headroom_proxy(arg0: String) -> napi::Result<String> {
    run_async(async move {
        let arg0 = crate::js::from_json(&arg0)?;
        let out = port::start_headroom_proxy(arg0).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `stopHeadroomProxy`.
#[napi(js_name = "stopHeadroomProxy")]
pub fn stop_headroom_proxy() -> napi::Result<String> {
    run(move || {
        let out = port::stop_headroom_proxy()?;
        crate::js::to_json(&out)
    })
}

/// `restartHeadroomProxy`.
#[napi(js_name = "restartHeadroomProxy")]
pub async fn restart_headroom_proxy(opts: String) -> napi::Result<String> {
    run_async(async move {
        let opts = crate::js::from_json(&opts)?;
        let out = port::restart_headroom_proxy(opts).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `getHeadroomLogTail`.
#[napi(js_name = "getHeadroomLogTail")]
pub fn get_headroom_log_tail(max_lines: Option<f64>) -> napi::Result<String> {
    run(move || {
        let out = port::get_headroom_log_tail(max_lines)?;
        crate::js::to_json(&out)
    })
}

/// `installHeadroomExtras`.
#[napi(js_name = "installHeadroomExtras")]
pub async fn install_headroom_extras(extras: String) -> napi::Result<String> {
    run_async(async move {
        let extras = crate::js::from_json(&extras)?;
        let out = port::install_headroom_extras(extras).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `uninstallHeadroomExtras`.
#[napi(js_name = "uninstallHeadroomExtras")]
pub async fn uninstall_headroom_extras(extras: String) -> napi::Result<String> {
    run_async(async move {
        let extras = crate::js::from_json(&extras)?;
        let out = port::uninstall_headroom_extras(extras).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `getInstallLogTail`.
#[napi(js_name = "getInstallLogTail")]
pub fn get_install_log_tail(max_lines: Option<f64>) -> napi::Result<String> {
    run(move || {
        let out = port::get_install_log_tail(max_lines)?;
        crate::js::to_json(&out)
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
    f: impl FnOnce(&mut wire::Reader, &mut wire::Writer) -> Result<(), String>,
) -> napi::Result<f64> {
    WIRE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some((input, output, len)) = guard.as_mut() else {
            return Err(napi::Error::from_reason(
                "rust-anything: the wire buffers are not registered",
            ));
        };
        let len = (len.first().copied().unwrap_or(0) as usize).min(input.len());
        let mut w = wire::Writer(SCRATCH.with(|s| std::mem::take(&mut *s.borrow_mut())));
        w.0.clear();
        let result = run(|| f(&mut wire::Reader::new(&input[..len]), &mut w));
        let keep = |w: wire::Writer| SCRATCH.with(|s| *s.borrow_mut() = w.0);
        match result {
            // A result of another shape than the TS type: JS runs the call through JSON.
            Err(e) if e.reason.starts_with(wire::MISMATCH) => {
                keep(w);
                return Ok(f64::NAN);
            }
            Err(e) => {
                keep(w);
                let mut m = wire::Writer::default();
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

static S_FIND_HEADROOM_BINARY_OUT: wire::Schema = wire::Schema::Dyn;

/// `findHeadroomBinary` over the binary wire.
#[napi(js_name = "findHeadroomBinaryWire")]
pub fn find_headroom_binary_wire() -> napi::Result<f64> {
    wire_io(|_r, w| {
        let out = &port::find_headroom_binary()?;
        wire::write_value(w, out, &S_FIND_HEADROOM_BINARY_OUT)?;
        Ok(())
    })
}

static S_FIND_PYTHON310_OUT: wire::Schema = wire::Schema::Dyn;

/// `findPython310` over the binary wire.
#[napi(js_name = "findPython310Wire")]
pub fn find_python310_wire() -> napi::Result<f64> {
    wire_io(|_r, w| {
        let out = &port::find_python310()?;
        wire::write_value(w, out, &S_FIND_PYTHON310_OUT)?;
        Ok(())
    })
}

static S_IS_LOOPBACK_HEADROOM_URL_0: wire::Schema = wire::Schema::Dyn;
static S_IS_LOOPBACK_HEADROOM_URL_OUT: wire::Schema = wire::Schema::Dyn;

/// `isLoopbackHeadroomUrl` over the binary wire.
#[napi(js_name = "isLoopbackHeadroomUrlWire")]
pub fn is_loopback_headroom_url_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let url: serde_json::Value = wire::read_value(r, &S_IS_LOOPBACK_HEADROOM_URL_0)?;
        let out = &port::is_loopback_headroom_url(url)?;
        wire::write_value(w, out, &S_IS_LOOPBACK_HEADROOM_URL_OUT)?;
        Ok(())
    })
}

static S_GET_INSTALLED_HEADROOM_EXTRAS_0: wire::Schema = wire::Schema::Dyn;
static S_GET_INSTALLED_HEADROOM_EXTRAS_OUT: wire::Schema = wire::Schema::Dyn;

/// `getInstalledHeadroomExtras` over the binary wire.
#[napi(js_name = "getInstalledHeadroomExtrasWire")]
pub fn get_installed_headroom_extras_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let python: serde_json::Value = wire::read_value(r, &S_GET_INSTALLED_HEADROOM_EXTRAS_0)?;
        let out = &port::get_installed_headroom_extras(python)?;
        wire::write_value(w, out, &S_GET_INSTALLED_HEADROOM_EXTRAS_OUT)?;
        Ok(())
    })
}

static S_IS_PID_ALIVE_0: wire::Schema = wire::Schema::Dyn;
static S_IS_PID_ALIVE_OUT: wire::Schema = wire::Schema::Dyn;

/// `isPidAlive` over the binary wire.
#[napi(js_name = "isPidAliveWire")]
pub fn is_pid_alive_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let pid: serde_json::Value = wire::read_value(r, &S_IS_PID_ALIVE_0)?;
        let out = &port::is_pid_alive(pid)?;
        wire::write_value(w, out, &S_IS_PID_ALIVE_OUT)?;
        Ok(())
    })
}

static S_GET_MANAGED_PID_OUT: wire::Schema = wire::Schema::Dyn;

/// `getManagedPid` over the binary wire.
#[napi(js_name = "getManagedPidWire")]
pub fn get_managed_pid_wire() -> napi::Result<f64> {
    wire_io(|_r, w| {
        let out = &port::get_managed_pid()?;
        wire::write_value(w, out, &S_GET_MANAGED_PID_OUT)?;
        Ok(())
    })
}

static S_STOP_HEADROOM_PROXY_OUT: wire::Schema = wire::Schema::Dyn;

/// `stopHeadroomProxy` over the binary wire.
#[napi(js_name = "stopHeadroomProxyWire")]
pub fn stop_headroom_proxy_wire() -> napi::Result<f64> {
    wire_io(|_r, w| {
        let out = &port::stop_headroom_proxy()?;
        wire::write_value(w, out, &S_STOP_HEADROOM_PROXY_OUT)?;
        Ok(())
    })
}

static S_GET_HEADROOM_LOG_TAIL_OUT: wire::Schema = wire::Schema::Dyn;

/// `getHeadroomLogTail` over the binary wire.
#[napi(js_name = "getHeadroomLogTailWire")]
pub fn get_headroom_log_tail_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let max_lines: Option<f64> = r.opt_js(|r| r.f64())?;
        let out = &port::get_headroom_log_tail(max_lines)?;
        wire::write_value(w, out, &S_GET_HEADROOM_LOG_TAIL_OUT)?;
        Ok(())
    })
}

static S_GET_INSTALL_LOG_TAIL_OUT: wire::Schema = wire::Schema::Dyn;

/// `getInstallLogTail` over the binary wire.
#[napi(js_name = "getInstallLogTailWire")]
pub fn get_install_log_tail_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let max_lines: Option<f64> = r.opt_js(|r| r.f64())?;
        let out = &port::get_install_log_tail(max_lines)?;
        wire::write_value(w, out, &S_GET_INSTALL_LOG_TAIL_OUT)?;
        Ok(())
    })
}
