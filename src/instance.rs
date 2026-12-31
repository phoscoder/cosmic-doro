//! One window at a time. A second launch (from the tray, the applet or the
//! app library) takes over from the running one: it learns the page and size
//! of the old window, which then quits, and opens its own in their place.
//!
//! Taking over, rather than asking the old window to raise itself, is what
//! brings the window to the front on Wayland: only the new process holds an
//! activation token, and GPUI accepts one only for a process's first window.
//! Nothing is lost, since the timer lives in files.
use crate::ui::View;
use serde::{Deserialize, Serialize};
use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct WindowState {
    page: String,
    width: f32,
    height: f32,
}

impl Default for WindowState {
    fn default() -> Self {
        Self { page: View::Timer.key().into(), width: 1040., height: 780. }
    }
}

/// What a later launch needs to know about this window.
#[derive(Clone, Default)]
pub struct Handoff {
    state: Arc<Mutex<WindowState>>,
    replaced: Arc<AtomicBool>,
}

impl Handoff {
    /// Take over from a running instance, if any, and answer later launches.
    pub fn claim() -> Self {
        Self::claim_at(&socket_path())
    }

    fn claim_at(path: &Path) -> Self {
        let handoff = Self::default();
        if let Some(state) = take_over(path) {
            *handoff.state.lock().unwrap() = state;
        }
        // Whoever owned the socket is quitting or gone.
        let _ = std::fs::remove_file(path);
        match UnixListener::bind(path) {
            Ok(listener) => {
                let answering = handoff.clone();
                std::thread::spawn(move || answering.answer(listener));
            }
            Err(error) => eprintln!("cosmic-doro: cannot listen for later launches: {error}"),
        }
        handoff
    }

    /// Give the window state to the next launch, once.
    fn answer(&self, listener: UnixListener) {
        for stream in listener.incoming().flatten() {
            let mut stream = stream;
            let json = serde_json::to_string(&*self.state.lock().unwrap()).unwrap_or_default();
            if writeln!(stream, "{json}").is_ok() {
                self.replaced.store(true, Ordering::Release);
                return;
            }
        }
    }

    /// Whether a later launch has taken over, so this one should quit.
    pub fn replaced(&self) -> bool {
        self.replaced.load(Ordering::Acquire)
    }

    pub fn view(&self) -> View {
        View::from_key(&self.state.lock().unwrap().page).unwrap_or_default()
    }

    pub fn set_view(&self, view: View) {
        self.state.lock().unwrap().page = view.key().into();
    }

    pub fn size(&self) -> (f32, f32) {
        let state = self.state.lock().unwrap();
        (state.width, state.height)
    }

    pub fn set_size(&self, width: f32, height: f32) {
        let mut state = self.state.lock().unwrap();
        (state.width, state.height) = (width, height);
    }
}

fn take_over(path: &Path) -> Option<WindowState> {
    let stream = UnixStream::connect(path).ok()?;
    // A hung instance must not keep this one from starting.
    stream.set_read_timeout(Some(Duration::from_secs(1))).ok()?;
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line).ok()?;
    serde_json::from_str(&line).ok()
}

/// In the runtime folder, which only this user can open.
fn socket_path() -> PathBuf {
    let dir = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(|| {
        let dir = doro::paths::state_dir();
        let _ = std::fs::create_dir_all(&dir);
        dir
    });
    dir.join("cosmic-doro.sock")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_launch_takes_over_page_and_size() {
        let path = std::env::temp_dir().join(format!("cosmic-doro-test-{}.sock", std::process::id()));
        // A stale socket file from a crash is no obstacle.
        std::fs::write(&path, "").unwrap();

        let first = Handoff::claim_at(&path);
        assert_eq!(first.view(), View::Timer);
        first.set_view(View::Reports);
        first.set_size(800., 600.);
        assert!(!first.replaced());

        let second = Handoff::claim_at(&path);
        assert_eq!((second.view(), second.size()), (View::Reports, (800., 600.)));
        // The first learns of it just after answering.
        for _ in 0..100 {
            if first.replaced() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(first.replaced() && !second.replaced());

        let third = Handoff::claim_at(&path);
        assert_eq!(third.view(), View::Reports, "the second answers in its turn");
        let _ = std::fs::remove_file(path);
    }
}
