//! The timer, settings and report as the window sees them. The truth lives in
//! files shared with the tray and the applet; this polls them.
use chrono::{Local, NaiveDate};
use doro::config::Settings;
use doro::engine::{self, Command, TimerState};
use doro::history::{self, Report};
use gpui_kit::Context;
use std::time::{Duration, SystemTime};

pub struct Doro {
    pub settings: Settings,
    pub timer: TimerState,
    pub now: i64,
    pub report: Report,
    pub tray_autostart: bool,
    history_mtime: Option<SystemTime>,
    settings_mtime: Option<SystemTime>,
    /// The day the report was built for; it goes stale at midnight.
    report_day: NaiveDate,
    /// Off in tests, which must not touch the user's files.
    persist: bool,
}

impl Doro {
    /// Load the shared state and keep following it.
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mut doro = Self {
            settings: Settings::load(),
            timer: engine::tick().0,
            tray_autostart: Settings::tray_autostart(),
            settings_mtime: doro::paths::mtime(&Settings::path()),
            persist: true,
            ..Self::detached()
        };
        doro.refresh_report();
        if doro.settings.tray_icon {
            Settings::spawn_tray();
        }
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_millis(250)).await;
                if this.update(cx, Self::tick).is_err() {
                    break;
                }
            }
        })
        .detach();
        doro
    }

    /// Default settings, an idle timer and no history, tied to no files.
    pub fn detached() -> Self {
        Self {
            settings: Settings::default(),
            timer: TimerState::default(),
            now: engine::now_ms(),
            report: Report::build(&[], Settings::default().daily_goal),
            tray_autostart: false,
            history_mtime: None,
            settings_mtime: None,
            report_day: Local::now().date_naive(),
            persist: false,
        }
    }

    fn tick(&mut self, cx: &mut Context<Self>) {
        let (timer, done) = engine::tick();
        // An idle or paused timer looks the same from one tick to the next.
        let mut changed = timer != self.timer || timer.is_running();
        self.timer = timer;
        self.now = engine::now_ms();
        let mtime = doro::paths::mtime(&Settings::path());
        if mtime != self.settings_mtime {
            self.settings_mtime = mtime;
            self.settings = Settings::load();
            self.report.goal = self.settings.daily_goal;
            changed = true;
        }
        if done.is_some()
            || history::file_mtime() != self.history_mtime
            || Local::now().date_naive() != self.report_day
        {
            self.refresh_report();
            changed = true;
        }
        if changed {
            cx.notify();
        }
    }

    fn refresh_report(&mut self) {
        self.history_mtime = history::file_mtime();
        self.report_day = Local::now().date_naive();
        self.report = Report::build(&history::load_all(), self.settings.daily_goal);
    }

    pub fn command(&mut self, command: Command, cx: &mut Context<Self>) {
        if self.persist {
            self.timer = engine::apply(command);
            self.now = engine::now_ms();
        }
        cx.notify();
    }

    /// Change a setting and share it with the tray and the applet.
    pub fn set(&mut self, change: impl FnOnce(&mut Settings), cx: &mut Context<Self>) {
        change(&mut self.settings);
        self.report.goal = self.settings.daily_goal;
        if self.persist {
            self.settings.save();
            self.settings_mtime = doro::paths::mtime(&Settings::path());
            if self.settings.tray_icon {
                Settings::spawn_tray();
            }
        }
        cx.notify();
    }

    pub fn set_tray_autostart(&mut self, on: bool, cx: &mut Context<Self>) {
        self.tray_autostart = on;
        if self.persist {
            Settings::set_tray_autostart(on);
        }
        cx.notify();
    }

    pub fn clear_history(&mut self, cx: &mut Context<Self>) {
        if self.persist {
            history::clear();
            self.refresh_report();
        } else {
            self.report = Report::build(&[], self.settings.daily_goal);
        }
        cx.notify();
    }
}
