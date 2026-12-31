//! GPUI front end: the shell with its sidebar, and the three pages.
mod charts;
mod doro_model;
mod kit;
mod reports;
mod ring;
mod settings;
mod shell;
mod sidebar;
mod text_scale;
mod timer;
mod widgets;

pub use doro_model::Doro;
pub use shell::Shell;

use gpui_kit::{App, KeyBinding, actions};
use kit::IconName;

actions!(
    cosmic_doro,
    [GoTimer, GoReports, GoSettings, ToggleSidebar, Quit, ModalCancel, ZoomIn, ZoomOut, ZoomReset]
);

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum View {
    #[default]
    Timer,
    Reports,
    Settings,
}

impl View {
    pub const ALL: [View; 3] = [View::Timer, View::Reports, View::Settings];

    pub fn label(self) -> &'static str {
        match self {
            View::Timer => "Timer",
            View::Reports => "Reports",
            View::Settings => "Settings",
        }
    }

    /// The name used on the command line (`--reports`).
    pub fn key(self) -> &'static str {
        match self {
            View::Timer => "timer",
            View::Reports => "reports",
            View::Settings => "settings",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|v| v.key() == key)
    }

    pub fn shortcut(self) -> &'static str {
        match self {
            View::Timer => "Ctrl+T",
            View::Reports => "Ctrl+R",
            View::Settings => "Ctrl+S",
        }
    }

    pub fn icon(self) -> IconName {
        match self {
            View::Timer => IconName::Timer,
            View::Reports => IconName::ChartColumn,
            View::Settings => IconName::Settings,
        }
    }
}

/// Context the shell sets on its root element, so its shortcuts leave text
/// inputs alone.
pub const SHELL_CONTEXT: &str = "Shell";
pub const MODAL_CONTEXT: &str = "Modal";

/// Load the fonts and theme the app with the saved style. Call after
/// `gpui_kit::init`.
pub fn init_theme(prefs: &crate::prefs::Prefs, cx: &mut App) {
    kit::fonts::load(cx);
    appearance_from(prefs).apply(cx);
}

/// The style and fonts saved in the preferences.
fn appearance_from(prefs: &crate::prefs::Prefs) -> kit::Appearance {
    kit::Appearance {
        style: kit::ThemeStyle::from_key(&prefs.style),
        font: prefs.font.clone().map(Into::into),
        mono_font: prefs.mono_font.clone().map(Into::into),
    }
}

/// The window background the theme style asks for.
pub fn window_background(cx: &App) -> gpui_kit::WindowBackgroundAppearance {
    use kit::ActivePalette as _;
    cx.palette().window_background
}

pub fn bind_keys(cx: &mut App) {
    let shell = Some(SHELL_CONTEXT);
    cx.bind_keys([
        KeyBinding::new("ctrl-t", GoTimer, shell),
        KeyBinding::new("ctrl-r", GoReports, shell),
        KeyBinding::new("ctrl-s", GoSettings, shell),
        KeyBinding::new("ctrl-b", ToggleSidebar, shell),
        KeyBinding::new("ctrl-=", ZoomIn, shell),
        KeyBinding::new("ctrl-+", ZoomIn, shell),
        KeyBinding::new("ctrl--", ZoomOut, shell),
        KeyBinding::new("ctrl-0", ZoomReset, shell),
        KeyBinding::new("ctrl-q", Quit, None),
        KeyBinding::new("escape", ModalCancel, Some(MODAL_CONTEXT)),
    ]);
}
