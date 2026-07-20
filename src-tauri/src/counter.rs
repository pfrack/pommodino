use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct BlockCounter {
    count: u64,
    path: PathBuf,
}

#[derive(Serialize, Deserialize)]
struct CounterFile {
    completed_blocks: u64,
}

impl BlockCounter {
    pub fn new(app_data_dir: &Path) -> Self {
        let path = app_data_dir.join("counter.json");
        let count = Self::read_from_disk(&path);
        BlockCounter { count, path }
    }

    #[allow(dead_code)]
    pub fn count(&self) -> u64 {
        self.count
    }

    pub fn increment(&mut self) -> u64 {
        self.count += 1;
        self.persist();
        self.count
    }

    pub fn reset(&mut self) {
        self.count = 0;
        self.persist();
    }

    fn read_from_disk(path: &Path) -> u64 {
        match fs::read_to_string(path) {
            Ok(data) => serde_json::from_str::<CounterFile>(&data)
                .map(|f| f.completed_blocks)
                .unwrap_or(0),
            Err(_) => 0,
        }
    }

    fn persist(&self) {
        if let Some(parent) = self.path.parent() {
            if let Err(e) = fs::create_dir_all(parent) {
                log::error!("counter: failed to create dir {}: {}", parent.display(), e);
                return;
            }
        }
        let data = CounterFile {
            completed_blocks: self.count,
        };
        let json = match serde_json::to_string(&data) {
            Ok(j) => j,
            Err(e) => {
                log::error!("counter: failed to serialize: {}", e);
                return;
            }
        };
        let tmp = self.path.with_extension("json.tmp");
        match fs::write(&tmp, &json) {
            Ok(()) => {
                if let Err(e) = fs::rename(&tmp, &self.path) {
                    log::error!("counter: failed to rename {} -> {}: {}", tmp.display(), self.path.display(), e);
                    let _ = fs::remove_file(&tmp);
                }
            }
            Err(e) => {
                log::error!("counter: failed to write {}: {}", tmp.display(), e);
            }
        }
    }
}

pub fn long_break_after() -> u64 {
    std::env::var("POMMODINO_LONG_BREAK_AFTER")
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
        .filter(|&n| n > 0)
        .unwrap_or(4)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serial_test::serial;
    use std::env;

    #[test]
    fn new_with_no_file_returns_zero() {
        let dir = env::temp_dir().join("pommodino_test_new_no_file");
        let _ = fs::remove_dir_all(&dir);
        let counter = BlockCounter::new(&dir);
        assert_eq!(counter.count(), 0);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn increment_persists_and_increases() {
        let dir = env::temp_dir().join("pommodino_test_increment");
        let _ = fs::remove_dir_all(&dir);
        let mut counter = BlockCounter::new(&dir);
        assert_eq!(counter.increment(), 1);
        assert_eq!(counter.increment(), 2);
        let counter2 = BlockCounter::new(&dir);
        assert_eq!(counter2.count(), 2);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn reset_persists_zero() {
        let dir = env::temp_dir().join("pommodino_test_reset");
        let _ = fs::remove_dir_all(&dir);
        let mut counter = BlockCounter::new(&dir);
        counter.increment();
        counter.increment();
        counter.reset();
        assert_eq!(counter.count(), 0);
        let counter2 = BlockCounter::new(&dir);
        assert_eq!(counter2.count(), 0);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn corrupt_file_defaults_to_zero() {
        let dir = env::temp_dir().join("pommodino_test_corrupt");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("counter.json"), "not json").unwrap();
        let counter = BlockCounter::new(&dir);
        assert_eq!(counter.count(), 0);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    #[serial]
    fn long_break_after_env_var_set() {
        env::set_var("POMMODINO_LONG_BREAK_AFTER", "6");
        assert_eq!(long_break_after(), 6);
        env::remove_var("POMMODINO_LONG_BREAK_AFTER");
    }

    #[test]
    #[serial]
    fn long_break_after_env_var_unset_defaults_to_4() {
        env::remove_var("POMMODINO_LONG_BREAK_AFTER");
        assert_eq!(long_break_after(), 4);
    }

    #[test]
    #[serial]
    fn long_break_after_env_var_zero_defaults_to_4() {
        env::set_var("POMMODINO_LONG_BREAK_AFTER", "0");
        assert_eq!(long_break_after(), 4);
        env::remove_var("POMMODINO_LONG_BREAK_AFTER");
    }
}
