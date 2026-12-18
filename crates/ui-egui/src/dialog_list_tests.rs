//! A list open in a dialog takes the next press on the dialog for itself: it only closes the list.

use crate::DesignApp;
use egui::accesskit::Role;
use egui::{Event, Modifiers, PointerButton, Pos2, Rect, pos2, vec2};
use serde_json::{Value, json};

fn frame(app: &mut DesignApp, ctx: &egui::Context, events: Vec<Event>) -> egui::FullOutput {
    let mut input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 900.0))), events, ..Default::default() };
    app.raw_input_hook(ctx, &mut input);
    let mut out = ctx.run_ui(input, |ui| {
        let ctx = ui.ctx().clone();
        app.logic(&ctx);
        app.ui(ui);
    });
    out.textures_delta.clear();
    out
}

fn settle(app: &mut DesignApp, ctx: &egui::Context) -> egui::FullOutput {
    for _ in 0..8 {
        frame(app, ctx, vec![]);
    }
    frame(app, ctx, vec![])
}

fn press(app: &mut DesignApp, ctx: &egui::Context, pos: Pos2) {
    let button = |pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    frame(app, ctx, vec![Event::PointerMoved(pos)]);
    frame(app, ctx, vec![button(true)]);
    frame(app, ctx, vec![button(false)]);
    settle(app, ctx);
}

/// The middle of the topmost `role` control (named `label`, if given) within the dialog's part of the window: the
/// Properties panel beside it has controls of the same names.
fn in_dialog(app: &mut DesignApp, ctx: &egui::Context, role: Role, label: Option<&str>) -> Pos2 {
    ctx.enable_accesskit();
    let out = settle(app, ctx);
    let update = out.platform_output.accesskit_update.expect("accessibility tree");
    update
        .nodes
        .iter()
        .filter(|(_, n)| n.role() == role && label.is_none_or(|l| n.label() == Some(l)))
        .filter_map(|(_, n)| n.bounds())
        .map(|b| pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32))
        .filter(|p| p.x > 250.0 && p.x < 1000.0 && p.y > 100.0 && p.y < 850.0)
        .min_by(|a, b| a.y.total_cmp(&b.y))
        .unwrap_or_else(|| panic!("no {role:?} {label:?} in the dialog"))
}

fn field(app: &DesignApp, name: &str) -> Option<Value> {
    app.ui.dialog.as_ref().and_then(|d| d.fields.get(name).cloned())
}

fn open() -> (DesignApp, egui::Context) {
    let ctx = crate::test_window::context();
    let mut app = DesignApp::new(designwaraq_engine::Session::new(), crate::Services::default());
    app.run("file.new", json!({})).unwrap();
    crate::dialogs::open_document_setup(&mut app);
    settle(&mut app, &ctx);
    (app, ctx)
}

#[test]
fn a_press_on_a_checkbox_under_an_open_list_only_closes_the_list() {
    let (mut app, ctx) = open();
    let list = in_dialog(&mut app, &ctx, Role::ComboBox, None);
    let checkbox = in_dialog(&mut app, &ctx, Role::CheckBox, Some("Facing Pages"));
    let before = field(&app, "facingPages").expect("Document Setup is open");
    press(&mut app, &ctx, list);
    press(&mut app, &ctx, checkbox);
    assert_eq!(field(&app, "facingPages"), Some(before.clone()), "the press that closes the list ticks nothing");
    press(&mut app, &ctx, checkbox);
    assert_ne!(field(&app, "facingPages"), Some(before), "with the list closed the checkbox answers");
}

#[test]
fn a_press_on_cancel_under_an_open_list_keeps_the_dialog() {
    let (mut app, ctx) = open();
    let list = in_dialog(&mut app, &ctx, Role::ComboBox, None);
    let cancel = in_dialog(&mut app, &ctx, Role::Button, Some("Cancel"));
    press(&mut app, &ctx, list);
    press(&mut app, &ctx, cancel);
    assert!(app.ui.dialog.is_some(), "the press that closes the list does not cancel");
    press(&mut app, &ctx, cancel);
    assert!(app.ui.dialog.is_none(), "with the list closed Cancel answers");
}
