//! Updates: `waraq-site-update` asks waraqapps.com (or the Waraq Hub), verifies and installs, and shows its own bar
//! under the app bar. Copies another program updates (a Launcher Nightly) never ask.

use serde_json::Value;

use crate::DesignApp;

#[derive(Default)]
pub(crate) struct Runtime {
    #[cfg(not(target_arch = "wasm32"))]
    updater: Option<waraq_site_update::ui::Updater>,
    /// «Restart now» was pressed and nothing is unsaved: the shell restarts.
    restart_requested: bool,
    /// Who updates this copy, when it is not the app itself.
    managed: Option<&'static str>,
}

#[cfg(not(target_arch = "wasm32"))]
impl DesignApp {
    /// Starts looking for updates of the published version (`version` with its `-waraq.N`).
    pub fn start_updates(&mut self, ctx: &egui::Context, version: &str) {
        if self.updates_rt.managed.is_none() {
            let cfg = waraq_site_update::Config::new("design", version);
            self.updates_rt.updater = Some(waraq_site_update::ui::Updater::start(cfg, ctx));
        }
    }

    /// The update bar as it looks once `version` is ready, for pictures: nothing is asked or downloaded.
    #[doc(hidden)]
    pub fn preview_update_bar(&mut self, ctx: &egui::Context, version: &str) {
        let cfg = waraq_site_update::Config::new("design", version);
        let ready = waraq_site_update::ui::Status::Ready { version: version.to_owned(), package: None };
        self.updates_rt.updater = Some(waraq_site_update::ui::Updater::with_status(cfg, ctx, ready));
    }

    /// This copy's updates are installed by `who`: nothing is asked or offered.
    pub fn set_updates_managed(&mut self, who: Option<&'static str>) {
        self.updates_rt.managed = who;
        if who.is_some() {
            self.updates_rt.updater = None;
        }
    }

    /// Whether the person asked to restart into the update.
    pub fn take_update_restart(&mut self) -> bool {
        std::mem::take(&mut self.updates_rt.restart_requested)
    }

    /// Installs the update and starts the new version. `true`: close this window now. The caller has let go of
    /// its single-instance lock, or the new version would hand itself back to this one.
    pub fn restart_to_update(&mut self) -> bool {
        self.updates_rt.updater.as_mut().is_some_and(|updater| updater.restart())
    }

    /// The program is closing: an update waiting to be installed is handed over.
    pub fn close_updates(&mut self) {
        if let Some(updater) = &self.updates_rt.updater {
            let _ = updater.closing();
        }
    }
}

/// Help ▸ Check for Updates.
pub(crate) fn check(app: &mut DesignApp) -> Result<Value, String> {
    if let Some(who) = app.updates_rt.managed {
        let message = crate::i18n::tr(&app.ui.language, "Updates are managed by {who}.").replace("{who}", who);
        app.status(message);
        return Ok(Value::Null);
    }
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(updater) = &mut app.updates_rt.updater {
        updater.check_now();
    }
    Ok(Value::Null)
}

/// The update bar, when there is something to say.
pub(crate) fn show(app: &mut DesignApp, ui: &mut egui::Ui) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        use waraq_site_update::ui::{Action, Lang};
        let lang = if app.ui.language == "ar" { Lang::Ar } else { Lang::En };
        let Some(updater) = &mut app.updates_rt.updater else { return };
        if updater.show(ui, lang) != Action::Restart {
            return;
        }
        // Unsaved work is never risked: it is saved first, then the restart is asked again.
        if app.session.documents().iter().any(|document| document.is_dirty()) {
            let message = crate::i18n::tr(&app.ui.language, "Save your documents, then restart to update.").to_string();
            app.status(message);
            return;
        }
        app.updates_rt.restart_requested = true;
    }
    #[cfg(target_arch = "wasm32")]
    let _ = (app, ui);
}
