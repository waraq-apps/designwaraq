//! Help › About DesignWaraq: tabs About · Contributors · Models. About shows the DesignWaraq icon,
//! the version, project links and the other Waraq apps; Contributors and Models are the upstream
//! compiled-in credits (`crate::credits`).

use designcraft_engine::links;
use egui::{Color32, Rect, Stroke, pos2, vec2};
use serde_json::json;

use crate::DesignApp;

/// The DesignWaraq icon, 256×256 unmultiplied RGBA (made from the Waraq Design System logo).
const MARK_RGBA: &[u8] = include_bytes!("../../../assets/app-icon/designwaraq-256.rgba");

/// The other Waraq apps (key, name, what it is). Names reach `tr`, so the Arabic interface shows the
/// approved Arabic names; apps without one keep their English name.
pub const SIBLINGS: &[(&str, &str, &str)] = &[
    ("pdf", "Waraq PDF", "reading, organizing and protecting PDFs"),
    ("write", "Waraq Write", "documents"),
    ("sheets", "Waraq Sheets", "spreadsheets"),
    ("slides", "Waraq Slides", "presentations"),
    ("mail", "Waraq Mail", "mail and calendar"),
    ("meet", "Waraq Meet", "meetings and chat"),
    ("photo", "PhotoWaraq", "image editing"),
    ("effect", "EffectWaraq", "motion graphics and visual effects"),
];

/// The About window's tabs, in `UiState::about_tab` order (`help.about {tab}` names them in lowercase).
pub const ABOUT_TABS: [&str; 3] = ["About", "Contributors", "Models"];

/// Paint the DesignWaraq icon into `rect` (square), on a painter that is not a `Ui`'s (a framework picture's).
pub fn paint_mark_in(ctx: &egui::Context, painter: &egui::Painter, rect: Rect) {
    let key = egui::Id::unique("designwaraq_mark");
    let tex: Option<egui::TextureHandle> = ctx.data(|d| d.get_temp(key));
    let tex = tex.unwrap_or_else(|| {
        let ci = egui::ColorImage::from_rgba_unmultiplied([256, 256], MARK_RGBA);
        let t = crate::widgets::load_texture(ctx, "designwaraq_mark", ci, egui::TextureOptions::LINEAR);
        ctx.data_mut(|d| d.insert_temp(key, t.clone()));
        t
    });
    let side = rect.width().min(rect.height());
    let r = Rect::from_center_size(rect.center(), vec2(side, side));
    painter.image(tex.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
}

pub fn show(app: &mut DesignApp, ctx: &egui::Context) {
    if !app.ui.about {
        return;
    }
    framework::show(app, ctx);
}

/// Help › About on the framework: a dialog with its three tabs, the same links, commands and credits.
mod framework {
    use super::{ABOUT_TABS, DesignApp, SIBLINGS, json, links, paint_mark_in};
    use craft_ui_panels::dialog::Dialog as FrameworkDialog;
    use craft_ui_panels::sections::{DialogRole, FooterButton};
    use craft_ui_widgets::buttons::{Button, Link};
    use craft_ui_widgets::choice::Segmented;
    use craft_ui_widgets::contract::{Bind, Entry, LeastWidth, Politeness, Props as _, Show as _, ShowContainer as _, Sizing, announce};
    use craft_ui_widgets::display::{Divider, Picture, PictureSize, Shade, Text};
    use craft_ui_widgets::layout_components::{Row, Stack};
    use craft_ui_widgets::list::{ThumbAspect, ThumbSize};
    use craft_ui_widgets::primitives::Span;
    use craft_ui_widgets::runtime::overlay::Backdrop;
    use craft_ui_widgets::style::TypeRole;
    use craft_ui_widgets::text::SelectableText;

    pub(super) fn show(app: &mut DesignApp, ctx: &egui::Context) {
        let lang = app.ui.language.clone();
        let tr = |s: &str| crate::i18n::tr(&lang, s).to_string();
        let mut opened = true;
        let mut open: Option<&'static str> = None;
        let mut urls: Vec<String> = Vec::new();
        let tab = app.ui.about_tab;
        let mut next_tab = tab;
        let shown = egui::Area::new(egui::Id::unique("about_framework_host")).order(egui::Order::Foreground).show(ctx, |ui| {
            FrameworkDialog::new(tr("About DesignWaraq"))
                .id_salt("about_dialog")
                .opened(Bind::bound(&mut opened))
                .backdrop(Backdrop::None)
                .closable(false)
                .outer_gesture(false)
                .close_on_enter(false)
                // Only the credit tabs resize: a dragged size stays through a tab change, and one taken from the narrow About
                // tab would leave the credit tables too narrow.
                .overlay(move |overlay| overlay.resizable(tab != 0))
                .least_width(if tab == 0 { LeastWidth::Dialog } else { LeastWidth::WideDialog })
                .buttons(vec![FooterButton::new(tr("  Close  ").trim().to_owned(), DialogRole::Cancel)])
                .show(ui, |ui, _| {
                    Stack::new().id_salt("about").fill_width().show(ui, |ui, _| {
                        let entries: Vec<Entry<String>> = ABOUT_TABS.iter().enumerate().map(|(i, l)| Entry::new(i.to_string(), tr(l))).collect();
                        let out = Segmented::new(tr("About DesignWaraq"), Bind::given(tab.to_string()), &entries).id_salt("about_tabs").show(ui);
                        if let Some(picked) = out.events.committed().and_then(|v| v.parse::<u8>().ok()) {
                            next_tab = picked;
                        }
                        match tab {
                            1 => urls.extend(crate::credits::contributors_framework(ui, &lang)),
                            2 => crate::credits::models_framework(ui, &lang),
                            _ => about_page(ui, &lang, &mut open, &mut urls),
                        }
                    });
                })
                .output
        });
        app.ui.about_tab = next_tab;
        app.ui.pending_urls.extend(urls);
        if !opened || shown.inner.closed.is_some() || shown.inner.picked.is_some() {
            app.ui.about = false;
        }
        if let Some(k) = open {
            let _ = app.run(&format!("help.{k}"), json!({}));
        }
    }

    fn about_page(ui: &mut egui::Ui, lang: &str, open: &mut Option<&'static str>, urls: &mut Vec<String>) {
        let tr = |s: &str| crate::i18n::tr(lang, s).to_string();
        Picture::painter("", ThumbAspect::SQUARE, move |cx, rect| paint_mark_in(cx.painter.ctx(), &cx.painter, rect))
            .id_salt("about_mark")
            .extent(PictureSize::Thumb(ThumbSize::Large))
            .show(ui);
        // The channel's own name and version: DesignCraft (stable) or DesignCraft Nightly.
        let channel = crate::channel::current();
        let app_name = match channel {
            crate::channel::Channel::Stable => tr("DesignWaraq"),
            crate::channel::Channel::NightlyV1 => channel.name().to_string(),
        };
        Text::new(app_name).role(TypeRole::Title).sizing(Sizing::FillWidth).show(ui);
        let version = format!("{} {}", tr("Version"), crate::channel::version());
        Row::new().id_salt("about_version_row").wrap(true).show(ui, |ui, _| {
            SelectableText::spans(tr("Version"), vec![Span::new(version.as_str()).muted()]).id_salt("about_version").multiline().show(ui);
            if Button::new(tr("Copy Version")).id_salt("about_copy_version").show(ui).clicked() {
                ui.ctx().copy_text(crate::channel::version().to_owned());
                announce(ui.ctx(), tr("Version copied"), Politeness::Polite);
            }
        });
        // A nightly build says which commit it was made from; the links below include Report an issue.
        if let Some(commit) = crate::channel::commit() {
            let short = commit.get(..12).unwrap_or(commit);
            Text::new(format!("nightly-v1 · {short}")).role(TypeRole::Caption).shade(Shade::Muted).sizing(Sizing::FillWidth).show(ui);
        }
        Text::new(tr("Page layout for print and screen — fast, open and scriptable.")).sizing(Sizing::FillWidth).show(ui);
        Text::new(tr("Part of the Waraq family.")).shade(Shade::Muted).sizing(Sizing::FillWidth).show(ui);
        Text::new("A modified version of DesignCraft by storytold, Apache-2.0 / MIT.")
            .role(TypeRole::Caption)
            .shade(Shade::Muted)
            .sizing(Sizing::FillWidth)
            .show(ui);
        Row::new().id_salt("about_links").wrap(true).show(ui, |ui, _| {
            for (text, key) in [("waraqapps.com", "website"), ("GitHub", "github"), ("Report an issue", "issues")]
            {
                if Link::new(tr(text)).url(links::get(key).unwrap_or_default().to_string()).id_salt(key).show(ui).clicked() {
                    *open = Some(key);
                }
            }
        });
        Divider::horizontal().show(ui);
        Text::new(tr("More Waraq apps")).role(TypeRole::BodyStrong).sizing(Sizing::FillWidth).show(ui);
        Row::new().id_salt("about_siblings").wrap(true).show(ui, |ui, _| {
            for (key, name, what) in SIBLINGS {
                let url = links::WEBSITE.to_string();
                if Button::new(tr(name)).id_salt(("about_sibling", *key)).tooltip(format!("{} — {url}", tr(what))).show(ui).clicked() {
                    urls.push(url);
                }
            }
        });
        Text::new(tr("Open source. No telemetry.")).role(TypeRole::Caption).shade(Shade::Muted).sizing(Sizing::FillWidth).show(ui);
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::{DesignApp, Rect, json, pos2, vec2};
    use egui::{Event, Key, Modifiers, OutputCommand, PointerButton, Pos2};
    use egui_kittest::kittest::{NodeT as _, Queryable as _};

    fn run_frame(app: &mut DesignApp, ctx: &egui::Context, events: Vec<Event>, native_menu_cmd: Option<&str>) -> egui::FullOutput {
        let mut input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 900.0))), events, ..Default::default() };
        app.raw_input_hook(ctx, &mut input);
        let mut cmd = native_menu_cmd;
        let mut out = ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            if let Some(id) = cmd.take() {
                crate::menus::activate_native(app, &ctx, id, &serde_json::Value::Null);
            }
            app.logic(&ctx);
            app.ui(ui);
        });
        out.textures_delta.clear();
        out
    }

    fn click(app: &mut DesignApp, ctx: &egui::Context, pos: Pos2) {
        run_frame(app, ctx, vec![Event::PointerMoved(pos)], None);
        run_frame(app, ctx, vec![Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }], None);
        run_frame(app, ctx, vec![Event::PointerButton { pos, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE }], None);
    }

    fn copied_texts(out: &egui::FullOutput) -> Vec<String> {
        out.platform_output
            .commands
            .iter()
            .filter_map(|cmd| match cmd {
                OutputCommand::CopyText(text) => Some(text.clone()),
                _ => None,
            })
            .collect()
    }

    fn version_node_rect(out: &egui::FullOutput, expected_value: &str) -> Option<Rect> {
        let update = out.platform_output.accesskit_update.as_ref()?;
        let (_, node) = update.nodes.iter().find(|(_, node)| node.role() == egui::accesskit::Role::Label && node.value() == Some(expected_value))?;
        let b = node.bounds()?;
        Some(Rect::from_min_max(pos2(b.x0 as f32, b.y0 as f32), pos2(b.x1 as f32, b.y1 as f32)))
    }

    #[test]
    fn about_version_is_selectable_and_copies_without_selecting_canvas() {
        let ctx = crate::test_window::context();
        ctx.enable_accesskit();
        let mut app = DesignApp::new(designcraft_engine::Session::new(), crate::Services::default());
        app.run("file.new", json!({})).unwrap();
        app.run("frame.create", json!({"rect": [36, 36, 200, 200]})).unwrap();
        app.run("edit.deselectAll", json!({})).unwrap();
        app.run("help.about", json!({})).unwrap();

        let expected = format!("Version {}", crate::channel::version());
        let mut out = run_frame(&mut app, &ctx, vec![], None);
        for _ in 0..5 {
            out = run_frame(&mut app, &ctx, vec![], None);
        }
        let rect = version_node_rect(&out, &expected).expect("About dialog exposes the Version label with bounds");

        // Clicking the version text focuses it; Select All + Copy copies the version text
        // without leaking Ctrl/Cmd+A to the document canvas behind the About dialog.
        click(&mut app, &ctx, pos2(rect.left() + 8.0, rect.center().y));
        run_frame(
            &mut app,
            &ctx,
            vec![
                Event::Key { key: Key::A, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::COMMAND },
                Event::Key { key: Key::A, physical_key: None, pressed: false, repeat: false, modifiers: Modifiers::COMMAND },
            ],
            None,
        );
        let out = run_frame(&mut app, &ctx, vec![Event::Copy], None);
        assert_eq!(copied_texts(&out), vec![expected.clone()]);
        assert!(app.session.active().unwrap().selection.items.is_empty(), "Select All must not select canvas items behind About");

        // Dragging across the version text selects a slice and Copy copies it.
        let start = pos2(rect.left() + 4.0, rect.center().y);
        let end = pos2(rect.left() + 36.0, rect.center().y);
        run_frame(&mut app, &ctx, vec![Event::PointerMoved(start)], None);
        run_frame(
            &mut app,
            &ctx,
            vec![Event::PointerButton { pos: start, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }],
            None,
        );
        run_frame(&mut app, &ctx, vec![Event::PointerMoved(end)], None);
        run_frame(
            &mut app,
            &ctx,
            vec![Event::PointerButton { pos: end, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE }],
            None,
        );
        let dragged = copied_texts(&run_frame(&mut app, &ctx, vec![Event::Copy], None));
        assert!(
            dragged.first().is_some_and(|s| !s.is_empty() && expected.starts_with(s) && s != &expected),
            "dragging selected a prefix slice of the version line: {dragged:?}"
        );

        // macOS native menu bar Select All and Copy also forward to the focused version text.
        run_frame(&mut app, &ctx, vec![], Some("edit.selectAll"));
        run_frame(&mut app, &ctx, vec![], None);
        run_frame(&mut app, &ctx, vec![], Some("edit.copy"));
        let native_out = run_frame(&mut app, &ctx, vec![], None);
        assert_eq!(copied_texts(&native_out), vec![expected]);
        assert!(app.session.active().unwrap().selection.items.is_empty(), "native Select All must not select canvas items behind About");
    }

    #[test]
    fn about_version_accessible_and_tab_passes_over() {
        let mut app = DesignApp::new(designcraft_engine::Session::new(), crate::Services::default());
        app.run("help.about", json!({})).unwrap();
        let mut h = crate::test_window::open(app, vec2(1280.0, 900.0));

        let expected = format!("Version {}", crate::channel::version());
        let version = h.get_by(|n| n.role() == egui::accesskit::Role::Label && n.value().as_deref() == Some(expected.as_str()));
        assert_eq!(version.accesskit_node().label().as_deref(), Some("Version"));
        assert!(version.rect().width() > 0.0 && version.rect().height() > 0.0);

        // Tabbing through the dialog passes over the read-only version text and reaches Copy Version without trapping focus.
        let mut reached_copy = false;
        for _ in 0..8 {
            h.key_press(Key::Tab);
            h.run_steps(2);
            let version = h.get_by(|n| n.role() == egui::accesskit::Role::Label && n.value().as_deref() == Some(expected.as_str()));
            assert!(!version.is_focused(), "Tab passes over read-only SelectableText");
            if h.get_by_role_and_label(egui::accesskit::Role::Button, "Copy Version").is_focused() {
                reached_copy = true;
            }
        }
        assert!(reached_copy, "Tab reaches the Copy Version button");
    }

    fn focused_button_label(out: &egui::FullOutput) -> Option<String> {
        let update = out.platform_output.accesskit_update.as_ref()?;
        update
            .nodes
            .iter()
            .find(|(id, node)| *id == update.focus && node.role() == egui::accesskit::Role::Button)
            .and_then(|(_, node)| node.label().map(str::to_owned))
    }

    fn status_texts(out: &egui::FullOutput) -> Vec<String> {
        let Some(update) = out.platform_output.accesskit_update.as_ref() else {
            return Vec::new();
        };
        update
            .nodes
            .iter()
            .filter(|(_, node)| node.role() == egui::accesskit::Role::Status)
            .filter_map(|(_, node)| node.label().or_else(|| node.value()).map(str::to_owned))
            .collect()
    }

    #[test]
    fn about_copy_version_works_by_keyboard_without_selecting_canvas() {
        let ctx = crate::test_window::context();
        ctx.enable_accesskit();
        let mut app = DesignApp::new(designcraft_engine::Session::new(), crate::Services::default());
        app.run("file.new", json!({})).unwrap();
        app.run("frame.create", json!({"rect": [36, 36, 200, 200]})).unwrap();
        app.run("edit.deselectAll", json!({})).unwrap();
        app.run("help.about", json!({})).unwrap();

        let mut out = run_frame(&mut app, &ctx, vec![], None);
        for _ in 0..5 {
            out = run_frame(&mut app, &ctx, vec![], None);
        }

        // Reach Copy Version strictly via keyboard Tab navigation with no pointer input.
        let mut reached = false;
        for _ in 0..16 {
            if focused_button_label(&out).as_deref() == Some("Copy Version") {
                reached = true;
                break;
            }
            let _ = run_frame(
                &mut app,
                &ctx,
                vec![
                    Event::Key { key: Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE },
                    Event::Key { key: Key::Tab, physical_key: None, pressed: false, repeat: false, modifiers: Modifiers::NONE },
                ],
                None,
            );
            out = run_frame(&mut app, &ctx, vec![], None);
        }
        assert!(reached, "keyboard Tab reaches the Copy Version button in About");

        // Activating Copy Version by keyboard copies the full version, announces confirmation,
        // keeps About open, and leaves the document selection behind About untouched.
        let pressed = run_frame(
            &mut app,
            &ctx,
            vec![
                Event::Key { key: Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE },
                Event::Key { key: Key::Enter, physical_key: None, pressed: false, repeat: false, modifiers: Modifiers::NONE },
            ],
            None,
        );
        let settled = run_frame(&mut app, &ctx, vec![], None);
        let copied: Vec<String> = copied_texts(&pressed).into_iter().chain(copied_texts(&settled)).collect();
        assert_eq!(copied, vec![crate::channel::version().to_owned()]);
        assert!(
            status_texts(&pressed).iter().chain(status_texts(&settled).iter()).any(|s| s.contains("Version copied")),
            "Copy Version announces spoken confirmation in the live status region"
        );
        assert!(app.ui.about, "activating Copy Version keeps the About dialog open");
        assert!(app.session.active().unwrap().selection.items.is_empty(), "keyboard Copy Version must not select canvas items behind About");
    }
}
