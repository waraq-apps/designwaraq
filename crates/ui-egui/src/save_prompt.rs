//! Unsaved Changes, as every Waraq program asks it (`waraq-save-prompt`): Save, Don't Save, Cancel. It shows the
//! `closeDocument` dialog's draft and answers it through the same `confirm` and `cancel` as every dialog.

use waraq_save_prompt::{Answer, Lang, SavePrompt};

use crate::DesignApp;

/// The card on screen, kept while its dialog is open so the focus is placed once.
#[derive(Default)]
pub(crate) struct State {
    /// The document asked about, and its card.
    card: Option<(u64, SavePrompt)>,
    icon: Option<egui::TextureHandle>,
}

pub(crate) fn show(app: &mut DesignApp, ctx: &egui::Context, enabled: bool) {
    let Some(dialog) = app.ui.dialog.as_ref() else { return };
    let uid = dialog.fields.get("uid").and_then(serde_json::Value::as_u64).unwrap_or_default();
    let title = crate::i18n::document_name(&app.ui.language, &dialog.s("title"));
    let lang = if app.ui.language == "ar" { Lang::Ar } else { Lang::En };
    if app.save_prompt.icon.is_none() {
        let png = include_bytes!("../../../assets/app-icon/hicolor/128x128/apps/com.waraqapps.designwaraq.png");
        app.save_prompt.icon = waraq_save_prompt::load_icon(ctx, png);
    }
    if app.save_prompt.card.as_ref().is_none_or(|(asked, _)| *asked != uid) {
        let mut card = SavePrompt::new(title);
        if let Some(icon) = &app.save_prompt.icon {
            card = card.icon(icon.id());
        }
        app.save_prompt.card = Some((uid, card));
    }
    let Some((_, card)) = &mut app.save_prompt.card else { return };
    let Some(answer) = card.show(ctx, lang) else { return };
    if !enabled {
        return;
    }
    app.save_prompt.card = None;
    match answer {
        Answer::Cancel => crate::dialogs::cancel(app),
        Answer::Save | Answer::DontSave => {
            if answer == Answer::DontSave
                && let Some(dialog) = &mut app.ui.dialog
            {
                dialog.fields.insert("discard".into(), serde_json::json!(true));
            }
            let _ = crate::dialogs::confirm(app);
        }
    }
}
