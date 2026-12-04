//! "Fix now" for every stuck browser at once. Chromium-based browsers get a
//! new network service (tabs stay); Firefox keeps its sockets in its main
//! process, so it has to be ended and started again. That restart is the one
//! part worth a confirmation: say plainly what comes back and what does not.

use rune::{El, col, row, text};
use rune_kit::{Button, ButtonVariant, Dialog, Kit};

use super::icons;
use super::parts::rgb;
use super::{Cmd, Page, Ui};
use crate::brand;
use crate::diagnose::{Report, is_firefox};
use crate::t;

/// Firefox has a stuck connection only a restart clears: no root helper to
/// close single sockets, and the VPN's routes are not still arriving.
pub fn firefox_needs_restart(report: &Report, helper: bool) -> bool {
    !helper
        && !report.waiting_for_routes()
        && report.stuck.iter().any(|s| is_firefox(&s.conn.process))
}

/// The stuck browsers other than Firefox, by their everyday names.
fn others(report: &Report) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for p in report.stuck_processes() {
        let name = browser_name(&p);
        if !is_firefox(&p) && !out.contains(&name) {
            out.push(name);
        }
    }
    out
}

/// `chrome.exe` → `Chrome`: the name people know a browser by.
pub fn browser_name(process: &str) -> String {
    let lower = process.to_ascii_lowercase();
    let stem = lower.strip_suffix(".exe").unwrap_or(&lower);
    match stem {
        "chrome" => "Chrome",
        "msedge" => "Edge",
        "brave" => "Brave",
        "chromium" | "chromium-browser" => "Chromium",
        "comet" => "Comet",
        "opera" => "Opera",
        "vivaldi" | "vivaldi-bin" => "Vivaldi",
        "browser" | "yandex_browser" => "Yandex",
        s if s.starts_with("firefox") => "Firefox",
        _ => return process.to_string(),
    }
    .to_string()
}

impl Ui {
    /// Whether "Fix now" would restart Firefox, so it asks first.
    pub fn firefox_needs_restart(&self) -> bool {
        self.published
            .as_ref()
            .is_some_and(|p| firefox_needs_restart(&p.report, p.helper))
    }

    /// "Fix now", from the window, the tray or a notification: fixes at once,
    /// or opens the confirmation when Firefox would be restarted. Returns
    /// whether the window has to be shown for that.
    pub fn request_fix(&mut self) -> bool {
        if self.firefox_needs_restart() {
            self.page = Page::Overview;
            self.fix_confirm = true;
            return true;
        }
        self.send(Cmd::FixNow);
        false
    }
}

/// One consequence with a leading icon.
fn item(icon: &'static rune::Icon, tint: rune::Color, s: String, k: &Kit) -> El {
    row()
        .key(format!("fix-confirm-{}", icon.name))
        .w_full()
        .gap(10.0)
        .items_start()
        .child(rune::icon(icon, 16.0).color(tint).mt(1.0))
        .child(
            text(s)
                .font(k.ty.small)
                .color(k.c.text_base)
                .grow(1.0)
                .shrink()
                .wrap(),
        )
}

fn body(s: &Ui, k: &Kit) -> El {
    let c = &k.c;
    let ok = rgb(brand::GREEN);
    let warn = rgb(brand::AMBER);
    let others = s
        .published
        .as_ref()
        .map(|p| others(&p.report))
        .unwrap_or_default();
    let lead = if others.is_empty() {
        t!("fix_confirm_lead")
    } else {
        t!("fix_confirm_lead_others", browsers = others.join(", "))
    };
    let cancel = Button::new(t!("cancel"))
        .variant(ButtonVariant::Neutral)
        .on_press(|s: &mut Ui| s.fix_confirm = false)
        .build(k)
        .key("fix-confirm-cancel");
    let go = Button::new(t!("fix_confirm_go"))
        .icon(&icons::WRENCH)
        .variant(ButtonVariant::Warning)
        .on_press(|s: &mut Ui| {
            s.fix_confirm = false;
            s.send(Cmd::FixWithFirefox);
        })
        .build(k)
        .key("fix-confirm-go");
    col()
        .key("fix-confirm-body")
        .w_full()
        .px(16.0)
        .pb(16.0)
        .gap(10.0)
        .child(
            text(lead)
                .font(k.ty.ui)
                .color(c.text_muted)
                .wrap()
                .w_full()
                .mb(4.0),
        )
        .child(item(
            &icons::CIRCLE_CHECK,
            ok,
            t!("firefox_confirm_tabs"),
            k,
        ))
        .child(item(
            &icons::EYE_OFF,
            warn,
            t!("firefox_confirm_private"),
            k,
        ))
        .child(item(
            &icons::FILE_TEXT,
            warn,
            t!("firefox_confirm_unsaved"),
            k,
        ))
        .child(item(&icons::CLOCK, warn, t!("firefox_confirm_recent"), k))
        .child(item(
            &icons::HISTORY,
            c.icon_muted,
            t!("firefox_confirm_restore"),
            k,
        ))
        .child(
            row()
                .key("fix-confirm-actions")
                .w_full()
                .mt(8.0)
                .gap(8.0)
                .child(rune::el().grow(1.0))
                .child(cancel)
                .child(go),
        )
}

/// Adds the dialog to `layers` while it is open.
pub fn dialog(s: &Ui, k: &Kit, layers: &mut Vec<El>) {
    Dialog::new("fix-confirm", t!("fix_confirm_title"))
        .width(500.0)
        .fit()
        .open(s.fix_confirm)
        .on_close(|s: &mut Ui| s.fix_confirm = false)
        .child(body(s, k))
        .build(k, layers);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browsers_get_their_everyday_names() {
        assert_eq!(browser_name("chrome.exe"), "Chrome");
        assert_eq!(browser_name("msedge.exe"), "Edge");
        assert_eq!(browser_name("vivaldi-bin"), "Vivaldi");
        assert_eq!(browser_name("firefox-bin"), "Firefox");
        assert_eq!(browser_name("other.exe"), "other.exe");
    }

    #[test]
    fn chrome_and_edge_are_fixed_at_once_without_asking() {
        let mut ui = super::super::tests::scene("stuck");
        assert!(!ui.firefox_needs_restart());
        assert!(!ui.request_fix(), "no window needed");
        assert!(!ui.fix_confirm);
    }

    #[test]
    fn a_stuck_firefox_asks_first_alone_or_beside_others() {
        for name in ["stuck-firefox", "fix-confirm"] {
            let mut ui = super::super::tests::scene(name);
            ui.fix_confirm = false;
            ui.page = Page::Hosts;
            assert!(ui.firefox_needs_restart(), "{name}");
            assert!(ui.request_fix(), "{name}: the window shows the question");
            assert!(ui.fix_confirm && ui.page == Page::Overview, "{name}");
        }
    }

    #[test]
    fn the_root_helper_or_settling_routes_need_no_firefox_restart() {
        let mut ui = super::super::tests::scene("stuck-firefox");
        ui.published.as_mut().unwrap().helper = true;
        assert!(
            !ui.firefox_needs_restart(),
            "the helper closes single sockets"
        );
        let mut ui = super::super::tests::scene("stuck-firefox");
        ui.published.as_mut().unwrap().report.settling = true;
        assert!(!ui.firefox_needs_restart(), "not while routes arrive");
    }

    #[test]
    fn the_other_browsers_are_named_once_without_firefox() {
        let ui = super::super::tests::scene("fix-confirm");
        let r = &ui.published.as_ref().unwrap().report;
        assert_eq!(others(r), vec!["Edge".to_string()]);
    }
}
