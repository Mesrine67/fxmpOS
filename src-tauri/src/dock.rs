use crate::commands::display::monitor_identifier;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_global_shortcut::GlobalShortcutExt;
use tauri_plugin_store::StoreExt;

#[cfg(any(windows, test))]
use std::sync::mpsc;
#[cfg(windows)]
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};

#[cfg(any(windows, test))]
fn spawn_ordered_worker<T: Send + 'static>(
    mut handle: impl FnMut(T) + Send + 'static,
) -> std::io::Result<mpsc::Sender<T>> {
    let (sender, receiver) = mpsc::channel();
    std::thread::Builder::new()
        .name("dock-shortcuts".into())
        .spawn(move || {
            for event in receiver {
                handle(event);
            }
        })?;
    Ok(sender)
}

#[cfg(any(windows, test))]
#[derive(Debug, PartialEq, Eq)]
enum ShortcutAction {
    Show,
    Hide,
    Toggle,
}

#[cfg(any(windows, test))]
#[derive(Default)]
struct ShortcutTracker {
    pressed_hold_mode: Option<bool>,
}

#[cfg(any(windows, test))]
impl ShortcutTracker {
    fn next(&mut self, pressed: bool, hold_mode: bool) -> Option<ShortcutAction> {
        if pressed {
            if self.pressed_hold_mode.is_some() {
                return None;
            }
            self.pressed_hold_mode = Some(hold_mode);
            Some(if hold_mode {
                ShortcutAction::Show
            } else {
                ShortcutAction::Toggle
            })
        } else if self.pressed_hold_mode.take() == Some(true) {
            Some(ShortcutAction::Hide)
        } else {
            None
        }
    }
}

#[cfg(windows)]
type ShortcutEvent = (AppHandle, tauri_plugin_global_shortcut::ShortcutState);

#[cfg(windows)]
pub struct ShortcutQueue {
    sender: Mutex<Option<mpsc::Sender<ShortcutEvent>>>,
    accepting: Arc<AtomicBool>,
}

#[cfg(windows)]
impl ShortcutQueue {
    pub fn new() -> std::io::Result<Self> {
        let accepting = Arc::new(AtomicBool::new(true));
        let worker_accepting = Arc::clone(&accepting);
        let mut tracker = ShortcutTracker::default();
        let sender = spawn_ordered_worker(move |(app, state)| {
            if worker_accepting.load(Ordering::Acquire) {
                handle_shortcut(app, state, &mut tracker);
            }
        })?;
        Ok(Self {
            sender: Mutex::new(Some(sender)),
            accepting,
        })
    }

    pub fn stop(&self) {
        self.accepting.store(false, Ordering::Release);
        if let Ok(mut sender) = self.sender.lock() {
            sender.take();
        }
    }
}

#[cfg(windows)]
pub fn enqueue_shortcut(app: &AppHandle, state: tauri_plugin_global_shortcut::ShortcutState) {
    if let Some(queue) = app.try_state::<ShortcutQueue>() {
        if let Ok(sender) = queue.sender.lock() {
            if let Some(sender) = sender.as_ref() {
                if sender.send((app.clone(), state)).is_err() {
                    log::warn!("Dock shortcut worker is unavailable");
                }
            }
        }
    }
}

#[cfg(windows)]
fn configure_monitor(app: &AppHandle) -> Result<(), String> {
    let selected = app
        .store("fxmp-settings.json")
        .ok()
        .and_then(|store| store.get("dockMonitorId"))
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_else(|| "primary".into());

    let available = app.available_monitors().map_err(|e| e.to_string())?;
    let primary = app
        .primary_monitor()
        .map_err(|e| e.to_string())?
        .as_ref()
        .map(monitor_identifier)
        .unwrap_or_else(|| "primary".into());
    let monitor = if selected == "primary"
        || available
            .iter()
            .any(|item| monitor_identifier(item) == selected)
    {
        selected
    } else {
        primary
    };
    tauri_plugin_dock::api::set_monitor(&monitor)
}

#[tauri::command]
pub async fn toggle_dock(app: AppHandle) -> Result<(), String> {
    #[cfg(windows)]
    {
        tauri::async_runtime::spawn_blocking(move || {
            configure_monitor(&app)?;
            tauri_plugin_dock::api::toggle()
        })
        .await
        .map_err(|error| error.to_string())?
    }
    #[cfg(not(windows))]
    {
        let _ = app;
        Err("Le dock natif est disponible uniquement sur Windows".into())
    }
}

#[tauri::command]
pub fn close_dock(_app: AppHandle) -> Result<(), String> {
    tauri_plugin_dock::api::close()
}

/// Transitional compatibility API; the FXMP settings UI no longer calls this.
#[tauri::command]
pub async fn open_dock_settings(_app: AppHandle) -> Result<(), String> {
    tauri_plugin_dock::api::open_settings()
}

#[cfg(windows)]
fn handle_shortcut(
    app: AppHandle,
    state: tauri_plugin_global_shortcut::ShortcutState,
    tracker: &mut ShortcutTracker,
) {
    let pressed = matches!(state, tauri_plugin_global_shortcut::ShortcutState::Pressed);
    let hold_mode = pressed && tauri_plugin_dock::api::is_hold_mode();
    let Some(action) = tracker.next(pressed, hold_mode) else {
        return;
    };
    let result = match action {
        ShortcutAction::Show => {
            configure_monitor(&app).and_then(|_| tauri_plugin_dock::api::show())
        }
        ShortcutAction::Hide => tauri_plugin_dock::api::hide(),
        ShortcutAction::Toggle => {
            configure_monitor(&app).and_then(|_| tauri_plugin_dock::api::toggle())
        }
    };
    if let Err(error) = result {
        log::warn!("Dock shortcut {action:?} failed: {error}");
    }
}

#[tauri::command]
pub fn set_dock_shortcut(
    app: AppHandle,
    current_shortcut: State<'_, std::sync::Mutex<String>>,
    shortcut: String,
) -> Result<(), String> {
    let mut current = current_shortcut
        .lock()
        .map_err(|_| "Impossible de synchroniser le raccourci du dock.".to_owned())?;
    if *current == shortcut {
        return Ok(());
    }
    app.global_shortcut()
        .register(shortcut.as_str())
        .map_err(|e| format!("Ce raccourci ne peut pas être enregistré : {e}"))?;
    if !current.is_empty() {
        if let Err(error) = app.global_shortcut().unregister(current.as_str()) {
            let _ = app.global_shortcut().unregister(shortcut.as_str());
            return Err(format!(
                "Impossible de remplacer l'ancien raccourci : {error}"
            ));
        }
    }
    // Unregistering the old shortcut can suppress its physical release.
    // End the previous hold in the same FIFO before using the replacement.
    #[cfg(windows)]
    if !current.is_empty() {
        enqueue_shortcut(&app, tauri_plugin_global_shortcut::ShortcutState::Released);
    }
    *current = shortcut;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn release_uses_mode_at_press_even_if_settings_change() {
        let mut tracker = ShortcutTracker::default();
        assert_eq!(tracker.next(true, true), Some(ShortcutAction::Show));
        assert_eq!(tracker.next(false, false), Some(ShortcutAction::Hide));
        assert_eq!(tracker.next(true, false), Some(ShortcutAction::Toggle));
        assert_eq!(tracker.next(false, true), None);
    }

    #[test]
    fn repeated_press_does_not_toggle_or_show_twice() {
        let mut tracker = ShortcutTracker::default();
        assert_eq!(tracker.next(false, true), None);
        assert_eq!(tracker.next(true, false), Some(ShortcutAction::Toggle));
        assert_eq!(tracker.next(true, true), None);
        assert_eq!(tracker.next(false, true), None);
        assert_eq!(tracker.next(true, true), Some(ShortcutAction::Show));
        assert_eq!(tracker.next(true, false), None);
        assert_eq!(tracker.next(false, false), Some(ShortcutAction::Hide));
    }

    #[test]
    fn shortcut_worker_preserves_order() {
        let (entered_tx, entered_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let (completed_tx, completed_rx) = mpsc::channel();
        let sender = spawn_ordered_worker(move |pressed: bool| {
            if pressed {
                entered_tx.send(()).unwrap();
                release_rx.recv().unwrap();
            }
            completed_tx.send(pressed).unwrap();
        })
        .unwrap();

        // Simulate slow monitor configuration on press, then a quick release.
        sender.send(true).unwrap();
        entered_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        sender.send(false).unwrap();
        assert!(completed_rx.try_recv().is_err());
        release_tx.send(()).unwrap();

        assert!(completed_rx.recv_timeout(Duration::from_secs(5)).unwrap());
        assert!(!completed_rx.recv_timeout(Duration::from_secs(5)).unwrap());
    }
}
