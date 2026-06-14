use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use serde::Serialize;
use tauri::{AppHandle, Emitter};

fn work_block_secs() -> u64 {
    std::env::var("POMMODINO_TEST_DURATION_SECS")
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
        .filter(|&n| n > 0)
        .unwrap_or(25 * 60)
}

#[derive(Clone)]
pub struct TimerState {
    running: Arc<AtomicBool>,
    completed: Arc<AtomicBool>,
    generation: Arc<AtomicU64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TimerStatus {
    Idle,
    Running,
    Completed,
}

impl TimerState {
    pub fn new() -> Self {
        TimerState {
            running: Arc::new(AtomicBool::new(false)),
            completed: Arc::new(AtomicBool::new(false)),
            generation: Arc::new(AtomicU64::new(0)),
        }
    }

    pub fn status(&self) -> TimerStatus {
        if self.running.load(Ordering::SeqCst) {
            TimerStatus::Running
        } else if self.completed.load(Ordering::SeqCst) {
            TimerStatus::Completed
        } else {
            TimerStatus::Idle
        }
    }

    pub fn start(&self) -> Result<u64, String> {
        match self.running.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst) {
            Ok(_) => {
                self.completed.store(false, Ordering::SeqCst);
                let gen = self.generation.fetch_add(1, Ordering::SeqCst).wrapping_add(1);
                Ok(gen)
            }
            Err(_) => Err("Timer already running".to_string()),
        }
    }

    pub fn cancel(&self) -> Result<(), String> {
        if !self.running.load(Ordering::SeqCst) {
            return Err("No timer running".to_string());
        }
        self.generation.fetch_add(1, Ordering::SeqCst);
        self.running.store(false, Ordering::SeqCst);
        Ok(())
    }

    pub fn complete(&self, gen: u64) -> bool {
        match self.generation.compare_exchange(gen, gen.wrapping_add(1), Ordering::SeqCst, Ordering::SeqCst) {
            Ok(_) => {
                self.running.store(false, Ordering::SeqCst);
                self.completed.store(true, Ordering::SeqCst);
                true
            }
            Err(_) => false,
        }
    }

    pub fn clear_completed(&self) {
        self.completed.store(false, Ordering::SeqCst);
    }
}

#[derive(Serialize)]
pub struct TimerStatusResponse {
    pub status: TimerStatus,
}

pub fn spawn_countdown(app: AppHandle, state: TimerState, gen: u64) {
    std::thread::spawn(move || {
        if let Err(e) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            std::thread::sleep(Duration::from_secs(work_block_secs()));
            if state.complete(gen) {
                let _ = app.emit("work-block-complete", ());
            }
        })) {
            eprintln!("pommodino: timer thread panicked: {:?}", e);
        }
    });
}

#[tauri::command]
pub fn start_timer(
    app: AppHandle,
    state: tauri::State<'_, TimerState>,
) -> Result<(), String> {
    let gen = state.start()?;
    let state = (*state).clone();
    spawn_countdown(app, state, gen);
    Ok(())
}

#[tauri::command]
pub fn cancel_timer(
    state: tauri::State<'_, TimerState>,
) -> Result<(), String> {
    state.cancel()
}

#[tauri::command]
pub fn get_timer_status(
    state: tauri::State<'_, TimerState>,
) -> TimerStatusResponse {
    TimerStatusResponse {
        status: state.status(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_initial_state_is_idle() {
        let state = TimerState::new();
        assert_eq!(state.status(), TimerStatus::Idle);
    }

    #[test]
    fn test_start_sets_running() {
        let state = TimerState::new();
        let gen = state.start().unwrap();
        assert_eq!(state.status(), TimerStatus::Running);
        assert_eq!(gen, 1);
    }

    #[test]
    fn test_start_while_running_fails() {
        let state = TimerState::new();
        state.start().unwrap();
        let result = state.start();
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Timer already running");
    }

    #[test]
    fn test_cancel_stops_running() {
        let state = TimerState::new();
        state.start().unwrap();
        state.cancel().unwrap();
        assert_eq!(state.status(), TimerStatus::Idle);
    }

    #[test]
    fn test_cancel_while_idle_fails() {
        let state = TimerState::new();
        let result = state.cancel();
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "No timer running");
    }

    #[test]
    fn test_complete_with_matching_generation() {
        let state = TimerState::new();
        let gen = state.start().unwrap();
        assert!(state.complete(gen));
        assert_eq!(state.status(), TimerStatus::Completed);
    }

    #[test]
    fn test_complete_with_stale_generation_does_nothing() {
        let state = TimerState::new();
        let gen = state.start().unwrap();
        state.cancel().unwrap();
        assert!(!state.complete(gen));
        assert_eq!(state.status(), TimerStatus::Idle);
    }

    #[test]
    fn test_cancel_and_restart_generation_race() {
        let state = TimerState::new();

        // First start (gen=1)
        let gen1 = state.start().unwrap();
        assert_eq!(gen1, 1);

        // Cancel bumps to gen=2
        state.cancel().unwrap();

        // Restart gives gen=3
        let gen3 = state.start().unwrap();
        assert_eq!(gen3, 3);

        // Stale thread from gen=1 tries to complete
        assert!(!state.complete(gen1));

        // Active timer is still running
        assert_eq!(state.status(), TimerStatus::Running);
    }

    #[test]
    fn test_complete_clears_running_sets_completed() {
        let state = TimerState::new();
        let gen = state.start().unwrap();
        state.complete(gen);
        assert_eq!(state.status(), TimerStatus::Completed);
    }

    #[test]
    fn test_start_after_completion_clears_completed() {
        let state = TimerState::new();

        // Complete first timer
        let gen = state.start().unwrap();
        state.complete(gen);
        assert_eq!(state.status(), TimerStatus::Completed);

        // Start second timer
        let gen2 = state.start().unwrap();
        assert_eq!(gen2, 3);
        assert_eq!(state.status(), TimerStatus::Running);
    }

    #[test]
    fn test_clear_completed_resets_status() {
        let state = TimerState::new();
        let gen = state.start().unwrap();
        state.complete(gen);
        assert_eq!(state.status(), TimerStatus::Completed);

        state.clear_completed();
        assert_eq!(state.status(), TimerStatus::Idle);
    }

    #[test]
    fn test_env_var_overrides_duration() {
        std::env::set_var("POMMODINO_TEST_DURATION_SECS", "7");
        assert_eq!(work_block_secs(), 7);
        std::env::remove_var("POMMODINO_TEST_DURATION_SECS");
        assert_eq!(work_block_secs(), 25 * 60);
    }
}
