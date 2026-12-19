//! Headless UI screenshots: renders the whole DesignWaraq window offscreen (wgpu) — works with a
//! locked screen or a hidden window, unlike `ui.screenshot`.
//!
//! `cargo run -p designwaraq-ui-egui --example ui_shot -- script.jsonl`
//!
//! The script is JSON lines. Each line is a control-channel request (`{"method": …, "params": …}`,
//! see `docs/control-protocol.md`), or `{"shot": "/abs/out.png"}` to save the window as PNG, or
//! `{"steps": n}` to run extra frames, `{"screen": [w, h], "ppp": n}` for another screen and scale,
//! `{"updateBar": version}` for the update bar and `{"account": "signin" | "expired" | "activated"}` for the licence screens. The window is 1440×900 pt at 2× and opens `file.newSample`
//! (unless the first line is `{"empty": true}`).

use designwaraq_engine::Session;
use designwaraq_ui_egui::{ControlRequest, DesignApp, Services};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use p256::ecdsa::{Signature, SigningKey, signature::Signer as _};
use std::{cell::RefCell, rc::Rc, sync::Arc};
use waraq_licence::{
    Licence,
    net::NoNetwork,
    token::{b64url, format_day},
    ui::{Access, AppName, Gate, Lang, LicenceState},
};

static READY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn main() {
    let path = std::env::args().nth(1).expect("usage: ui_shot script.jsonl");
    let script = std::fs::read_to_string(&path).expect("read script");
    let services = Services {
        write: Some(Box::new(|p: &str, b: &[u8]| std::fs::write(p, b).map_err(|e| e.to_string()))),
        read: Some(Box::new(|p: &str| std::fs::read(p).map_err(|e| e.to_string()))),
        ..Default::default()
    };
    let (tx, rx) = std::sync::mpsc::channel::<ControlRequest>();
    let mut app = DesignApp::new(Session::new(), services).with_control(rx);
    app.integrated_titlebar = cfg!(target_os = "macos");
    app.custom_titlebar = cfg!(target_os = "windows");
    let lines: Vec<serde_json::Value> =
        script.lines().filter(|l| !l.trim().is_empty()).map(|l| serde_json::from_str(l).expect("json line")).collect();
    if lines.first().is_none_or(|l| l.get("empty").is_none()) {
        let _ = app.run("file.newSample", serde_json::json!({}));
    }
    // The waraq UI framework's runtime goes on the context before its first pass, as the desktop shell does.
    let ctx = egui::Context::default();
    app.install_framework(&ctx);
    // The licence screen (`{"account": ...}`), shown as the program shows it, with no network and no account of
    // this computer.
    let gate: Rc<RefCell<Option<Gate>>> = Rc::default();
    let shown_gate = gate.clone();
    let mut harness = egui_kittest::Harness::builder()
        .with_context(ctx)
        .with_size(egui::vec2(1440.0, 900.0))
        .with_step_dt(1.0 / 60.0)
        .with_pixels_per_point(2.0)
        .with_max_steps(1_000_000)
        .wgpu()
        .build_ui_state(
            move |ui, app: &mut DesignApp| {
                // The builder runs frames before `max_texture_side` can be raised: wait for it.
                if !READY.load(std::sync::atomic::Ordering::Relaxed) {
                    return;
                }
                let ctx = ui.ctx().clone();
                app.logic(&ctx);
                let lang_of = if app.interface_language() == "ar" { Lang::Ar } else { Lang::En };
                if let Some(gate) = shown_gate.borrow_mut().as_mut() {
                    if gate.show(ui, lang_of) == Access::Blocked {
                        return;
                    }
                }
                match shown_gate.borrow_mut().as_mut() {
                    Some(gate) => app.ui_with(ui, &mut |ui| {
                        if matches!(gate.state(), LicenceState::Grace | LicenceState::ReadOnly) {
                            egui::Panel::top("licence-notice").frame(egui::Frame::new()).show(ui, |ui| gate.notice_bar(ui, lang_of));
                        }
                    }),
                    None => app.ui(ui),
                }
            },
            app,
        );
    harness.input_mut().max_texture_side = Some(8192);
    READY.store(true, std::sync::atomic::Ordering::Relaxed);
    step_n(&mut harness, 6);
    for l in lines {
        if std::env::var_os("UI_SHOT_TRACE").is_some() {
            eprintln!("> {l}");
        }
        if let Some(p) = l.get("shot").and_then(|v| v.as_str()) {
            step_n(&mut harness, 3);
            match harness.render() {
                Ok(img) => {
                    img.save(p).expect("save png");
                    println!("{p}");
                }
                Err(e) => eprintln!("render failed: {e}"),
            }
        } else if let Some(size) = l.get("screen").and_then(|v| v.as_array()) {
            // A screen at another scale: its size in points, then `ppp` pixels to the point.
            let side = |i: usize| size.get(i).and_then(|v| v.as_f64()).unwrap_or(900.0) as f32;
            harness.set_size(egui::vec2(side(0), side(1)));
            harness.set_pixels_per_point(l.get("ppp").and_then(|v| v.as_f64()).unwrap_or(2.0) as f32);
            step_n(&mut harness, 8);
        } else if let Some(version) = l.get("updateBar").and_then(|v| v.as_str()) {
            let ctx = harness.ctx.clone();
            harness.state_mut().preview_update_bar(&ctx, version);
            step_n(&mut harness, 6);
        } else if let Some(state) = l.get("account").and_then(|v| v.as_str()) {
            // `signin` has no licence; `expired` and `activated` hold one signed here with a key made for pictures,
            // ended 20 days ago or with 100 days left.
            let screen = licence_screen(state);
            *gate.borrow_mut() = Some(screen);
            for _ in 0..40 {
                step_n(&mut harness, 2);
                std::thread::sleep(std::time::Duration::from_millis(20));
                if gate.borrow().as_ref().is_some_and(Gate::settled) {
                    break;
                }
            }
            step_n(&mut harness, 8);
        } else if let Some(n) = l.get("steps").and_then(|v| v.as_u64()) {
            step_n(&mut harness, n as usize);
        } else if let Some(m) = l.get("method").and_then(|v| v.as_str()) {
            let (req, reply) = ControlRequest::new(m, l.get("params").cloned().unwrap_or_default());
            tx.send(req).expect("send");
            // Pointer/keyboard input is injected one event per frame.
            for _ in 0..40 {
                step(&mut harness);
                if let Ok(r) = reply.try_recv() {
                    let s = r.to_string();
                    println!("{m}: {}", &s[..s.len().min(300)]);
                    break;
                }
            }
            step_n(&mut harness, 2);
        }
        // Frames that aren't rendered keep their texture changes for the next render: a script
        // that edits a long document (every edit redraws the Pages panel's thumbnails) without
        // screenshots piled them up until the shot's render timed out on the GPU. Render each line.
        if l.get("shot").is_none() {
            let _ = harness.render();
        }
    }
}

/// One frame, with the app's synthetic input (`ui.click`, `ui.drag`, `ui.key`) injected like the
/// windowed app's raw-input hook does.
fn step(harness: &mut egui_kittest::Harness<'_, DesignApp>) {
    let mut raw = std::mem::take(harness.input_mut());
    let ctx = harness.ctx.clone();
    harness.state_mut().raw_input_hook(&ctx, &mut raw);
    *harness.input_mut() = raw;
    harness.step();
}

fn step_n(harness: &mut egui_kittest::Harness<'_, DesignApp>, n: usize) {
    for _ in 0..n {
        step(harness);
    }
}

fn licence_screen(state: &str) -> Gate {
    let key = SigningKey::from_slice(&[7u8; 32]).expect("a fixed test key");
    let mut config = waraq_licence::Config::new("design", env!("CARGO_PKG_VERSION"));
    config.data_dir = std::env::temp_dir().join(format!("designwaraq-shot-{}-{state}", std::process::id()));
    let _ = std::fs::create_dir_all(&config.data_dir);
    config.bypass = false;
    config.test_key = None;
    config.public_key = STANDARD.encode(&key.verifying_key().to_encoded_point(false).as_bytes()[1..]);
    let licence = Licence::with_transport(config, Arc::new(NoNetwork));
    if state != "signin" {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
        let today = now / 86_400;
        let end = format_day(today + if state == "expired" { -20 } else { 100 });
        let payload = serde_json::json!({ "v": 1, "sub": "name@example.com", "name": "Someone", "deviceId": licence.device_id(),
            "products": { "design": { "plan": "1y", "start": format_day(today - 200), "end": end } },
            "iat": now - 60, "checkBy": null });
        let body = b64url(payload.to_string().as_bytes());
        let signature: Signature = key.sign(body.as_bytes());
        assert!(licence.accept(&format!("{body}.{}", b64url(&signature.to_bytes()))), "the picture's licence is accepted");
    }
    let mut screen = Gate::with_licence(Arc::new(licence), AppName::new("DesignWaraq", "تصميم ورق"));
    if state != "expired" {
        screen.open_account();
    }
    screen
}
