//! JS bindings for `src/lib/tunnel/tailscale/`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod wire;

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

/// `probeUrlAlive`.
#[napi(js_name = "probeUrlAlive")]
pub async fn probe_url_alive(url: String) -> napi::Result<String> {
    run_async(async move {
        let url = js_bridge::js::from_json(&url)?;
        let out = port::probe_url_alive(url).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `waitForHealth`.
#[napi(js_name = "waitForHealth")]
pub async fn wait_for_health(
    url: String,
    cancel_token: String,
    arg2: String,
) -> napi::Result<String> {
    run_async(async move {
        let url = js_bridge::js::from_json(&url)?;
        let cancel_token = js_bridge::js::from_json(&cancel_token)?;
        let arg2 = js_bridge::js::from_json(&arg2)?;
        let out = port::wait_for_health(url, cancel_token, arg2).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `getTailscaleService`.
#[napi(js_name = "getTailscaleService")]
pub fn get_tailscale_service() -> napi::Result<String> {
    run(move || {
        let out = port::get_tailscale_service()?;
        js_bridge::js::to_json(&out)
    })
}

/// `isTailscaleReconnecting`.
#[napi(js_name = "isTailscaleReconnecting")]
pub fn is_tailscale_reconnecting() -> napi::Result<String> {
    run(move || {
        let out = port::is_tailscale_reconnecting()?;
        js_bridge::js::to_json(&out)
    })
}

/// `disableTailscale`.
#[napi(js_name = "disableTailscale")]
pub async fn disable_tailscale() -> napi::Result<String> {
    run_async(async move {
        let mut stdout = String::new();
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::disable_tailscale(&mut stdout).await {
                Ok(out) => (serde_json::to_value(&out).map_err(|e| e.to_string())?, None),
                Err(e) => (js_bridge::js::undefined(), Some(e)),
            };
        let after = serde_json::Map::new();
        js_bridge::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": stdout }),
        )
    })
    .await
}

/// `getTailscaleStatus`.
#[napi(js_name = "getTailscaleStatus")]
pub async fn get_tailscale_status() -> napi::Result<String> {
    run_async(async move {
        let out = port::get_tailscale_status().await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `isTailscaleInstalled`.
#[napi(js_name = "isTailscaleInstalled")]
pub fn is_tailscale_installed() -> napi::Result<String> {
    run(move || {
        let out = port::is_tailscale_installed()?;
        js_bridge::js::to_json(&out)
    })
}

/// `isSystemDaemonRunning`.
#[napi(js_name = "isSystemDaemonRunning")]
pub fn is_system_daemon_running() -> napi::Result<String> {
    run(move || {
        let out = port::is_system_daemon_running()?;
        js_bridge::js::to_json(&out)
    })
}

/// `getTailscaleFunnelUrl`.
#[napi(js_name = "getTailscaleFunnelUrl")]
pub fn get_tailscale_funnel_url(port: String) -> napi::Result<String> {
    run(move || {
        let port = js_bridge::js::from_json(&port)?;
        let out = port::get_tailscale_funnel_url(port)?;
        js_bridge::js::to_json(&out)
    })
}

/// `installTailscale`.
#[napi(js_name = "installTailscale")]
pub async fn install_tailscale(
    sudo_password: String,
    hostname: String,
    on_progress: String,
) -> napi::Result<String> {
    run_async(async move {
        let sudo_password = js_bridge::js::from_json(&sudo_password)?;
        let hostname = js_bridge::js::from_json(&hostname)?;
        let on_progress = js_bridge::js::from_json(&on_progress)?;
        let out = port::install_tailscale(sudo_password, hostname, on_progress).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `isDaemonAlive`.
#[napi(js_name = "isDaemonAlive")]
pub fn is_daemon_alive() -> napi::Result<String> {
    run(move || {
        let out = port::is_daemon_alive()?;
        js_bridge::js::to_json(&out)
    })
}

/// `startDaemonWithPassword`.
#[napi(js_name = "startDaemonWithPassword")]
pub async fn start_daemon_with_password(sudo_password: String) -> napi::Result<String> {
    run_async(async move {
        let sudo_password = js_bridge::js::from_json(&sudo_password)?;
        let mut stdout = String::new();
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::start_daemon_with_password(sudo_password, &mut stdout).await {
                Ok(_) => (js_bridge::js::undefined(), None),
                Err(e) => (js_bridge::js::undefined(), Some(e)),
            };
        let after = serde_json::Map::new();
        js_bridge::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": stdout }),
        )
    })
    .await
}

/// `startFunnel`.
#[napi(js_name = "startFunnel")]
pub async fn start_funnel(port: String) -> napi::Result<String> {
    run_async(async move {
        let port = js_bridge::js::from_json(&port)?;
        let mut stdout = String::new();
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::start_funnel(port, &mut stdout).await {
                Ok(out) => (serde_json::to_value(&out).map_err(|e| e.to_string())?, None),
                Err(e) => (js_bridge::js::undefined(), Some(e)),
            };
        let after = serde_json::Map::new();
        js_bridge::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": stdout }),
        )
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

static S_GET_TAILSCALE_SERVICE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `getTailscaleService` over the binary wire.
#[napi(js_name = "getTailscaleServiceWire")]
pub fn get_tailscale_service_wire() -> napi::Result<f64> {
    wire_io(|_r, w| {
        let out = &port::get_tailscale_service()?;
        js_bridge::wire::write_value(w, out, &S_GET_TAILSCALE_SERVICE_OUT)?;
        Ok(())
    })
}

static S_IS_TAILSCALE_RECONNECTING_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `isTailscaleReconnecting` over the binary wire.
#[napi(js_name = "isTailscaleReconnectingWire")]
pub fn is_tailscale_reconnecting_wire() -> napi::Result<f64> {
    wire_io(|_r, w| {
        let out = &port::is_tailscale_reconnecting()?;
        js_bridge::wire::write_value(w, out, &S_IS_TAILSCALE_RECONNECTING_OUT)?;
        Ok(())
    })
}

static S_IS_TAILSCALE_INSTALLED_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `isTailscaleInstalled` over the binary wire.
#[napi(js_name = "isTailscaleInstalledWire")]
pub fn is_tailscale_installed_wire() -> napi::Result<f64> {
    wire_io(|_r, w| {
        let out = &port::is_tailscale_installed()?;
        js_bridge::wire::write_value(w, out, &S_IS_TAILSCALE_INSTALLED_OUT)?;
        Ok(())
    })
}

static S_IS_SYSTEM_DAEMON_RUNNING_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `isSystemDaemonRunning` over the binary wire.
#[napi(js_name = "isSystemDaemonRunningWire")]
pub fn is_system_daemon_running_wire() -> napi::Result<f64> {
    wire_io(|_r, w| {
        let out = &port::is_system_daemon_running()?;
        js_bridge::wire::write_value(w, out, &S_IS_SYSTEM_DAEMON_RUNNING_OUT)?;
        Ok(())
    })
}

static S_GET_TAILSCALE_FUNNEL_URL_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_GET_TAILSCALE_FUNNEL_URL_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `getTailscaleFunnelUrl` over the binary wire.
#[napi(js_name = "getTailscaleFunnelUrlWire")]
pub fn get_tailscale_funnel_url_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let port: serde_json::Value = js_bridge::wire::read_value(r, &S_GET_TAILSCALE_FUNNEL_URL_0)?;
        let out = &port::get_tailscale_funnel_url(port)?;
        js_bridge::wire::write_value(w, out, &S_GET_TAILSCALE_FUNNEL_URL_OUT)?;
        Ok(())
    })
}

static S_IS_DAEMON_ALIVE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `isDaemonAlive` over the binary wire.
#[napi(js_name = "isDaemonAliveWire")]
pub fn is_daemon_alive_wire() -> napi::Result<f64> {
    wire_io(|_r, w| {
        let out = &port::is_daemon_alive()?;
        js_bridge::wire::write_value(w, out, &S_IS_DAEMON_ALIVE_OUT)?;
        Ok(())
    })
}