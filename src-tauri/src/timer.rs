use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

#[derive(Clone)]
pub struct TimerState {
    running: Arc<AtomicBool>,
    completed: Arc<AtomicBool>,
    generation: Arc<AtomicU64>,
}

#[derive(Debug, Clone, PartialEq)]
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
        if self.running.load(Ordering::SeqCst) {
            return Err("Timer already running".to_string());
        }
        self.completed.store(false, Ordering::SeqCst);
        self.running.store(true, Ordering::SeqCst);
        let gen = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
        Ok(gen)
    }

    pub fn cancel(&self) -> Result<(), String> {
        if !self.running.load(Ordering::SeqCst) {
            return Err("No timer running".to_string());
        }
        self.running.store(false, Ordering::SeqCst);
        self.generation.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    pub fn complete(&self, gen: u64) -> bool {
        if !self.running.load(Ordering::SeqCst) || self.generation.load(Ordering::SeqCst) != gen {
            return false;
        }
        self.running.store(false, Ordering::SeqCst);
        self.completed.store(true, Ordering::SeqCst);
        true
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    pub fn is_completed(&self) -> bool {
        self.completed.load(Ordering::SeqCst)
    }
}
