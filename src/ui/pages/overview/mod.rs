//! The Overview page: the status hero, what is wrong, the VPN session,
//! counters, details and the latest events. Each part lives in its own module.

mod check;
mod details;
mod flow;
mod hero;
mod paused;
mod problems;
mod session;
mod stats;

use rune::{El, col, row};
use rune_kit::Kit;

use crate::diagnose::{Report, Status};
use crate::t;
use crate::ui::Ui;
use crate::ui::parts::page;

/// What every part of the page reads: the window state and the latest report.
struct Ctx<'a> {
    s: &'a Ui,
    k: &'a Kit,
    report: Option<&'a Report>,
    status: Option<Status>,
    /// Whether the Linux root helper can close single sockets.
    helper: bool,
}

impl<'a> Ctx<'a> {
    fn new(s: &'a Ui, k: &'a Kit) -> Ctx<'a> {
        let published = s.published.as_ref();
        Ctx {
            s,
            k,
            report: published.map(|p| &p.report),
            status: s.status(),
            helper: published.is_some_and(|p| p.helper),
        }
    }

    /// The VPN's routes are still arriving, so problems are not news yet.
    fn waiting(&self) -> bool {
        self.report.is_some_and(Report::waiting_for_routes)
    }
}

pub fn overview(s: &Ui, k: &Kit) -> El {
    let cx = Ctx::new(s, k);
    let mut content = vec![hero::hero(&cx)];
    content.extend(paused::banner(&cx));
    // Two columns when the window is wide enough, stacked when it is not.
    let mut main = col().key("main").grow(3.0).min_w(320.0).gap(18.0);
    main = main
        .children(problems::problems(&cx))
        .children(session::card(&cx))
        .child(stats::stats(&cx))
        .child(details::disclosure(&cx));
    let mut columns = row().key("columns").w_full().gap(18.0).flex_wrap();
    columns = columns.child(main);
    let recent = details::recent(&cx);
    if !recent.is_empty() {
        columns = columns.child(
            col()
                .key("side")
                .grow(2.0)
                .min_w(280.0)
                .gap(10.0)
                .children(recent),
        );
    }
    content.push(columns);
    page("overview", k, t!("nav_overview"), None, content)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::demo::SCENES;

    fn scene(name: &str) -> Ui {
        let mut ui = Ui::default();
        (SCENES
            .iter()
            .find(|(n, _)| *n == name)
            .expect("scene exists")
            .1)(&mut ui);
        ui
    }

    #[test]
    fn a_healthy_state_is_not_waiting() {
        let (ui, kit) = (scene("ok"), rune_theme_opencode::kit(true));
        let cx = Ctx::new(&ui, kit);
        assert!(!cx.waiting());
    }

    #[test]
    fn routes_arriving_count_as_waiting() {
        let (ui, kit) = (scene("settling"), rune_theme_opencode::kit(true));
        let cx = Ctx::new(&ui, kit);
        assert!(cx.waiting());
        assert_eq!(cx.status, Some(Status::Settling));
    }
}
