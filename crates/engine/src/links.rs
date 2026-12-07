//! Project links (Help menu, About, start screen, CLI, MCP).
//!
//! DesignWaraq is a modified version of DesignCraft by storytold (see WARAQ-NOTICE.md). The
//! upstream community links were removed.

use serde_json::{Value, json};

/// The app's internal slug (crate, binary and settings names are unchanged from upstream).
pub const APP: &str = "designcraft";
/// The Waraq family's website.
pub const WEBSITE: &str = "https://waraqapps.com";
/// This fork's source repository.
pub const GITHUB: &str = "https://github.com/waraq-apps/designwaraq";
/// Where to report bugs and request features.
pub const ISSUES: &str = "https://github.com/waraq-apps/designwaraq/issues";

/// All links as JSON (the `app.links` command).
pub fn all() -> Value {
    json!({
        "website": WEBSITE,
        "github": GITHUB,
        "issues": ISSUES,
    })
}

/// A link by key (`website`, `github`, `issues`).
pub fn get(key: &str) -> Option<&'static str> {
    Some(match key {
        "website" => WEBSITE,
        "github" => GITHUB,
        "issues" => ISSUES,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_point_at_waraq() {
        assert!(GITHUB.ends_with("/waraq-apps/designwaraq"));
        assert!(ISSUES.starts_with(GITHUB));
        for k in ["website", "github", "issues"] {
            assert!(get(k).is_some_and(|u| u.starts_with("https://")), "{k}");
            assert_eq!(all()[k], get(k).unwrap());
        }
    }
}
