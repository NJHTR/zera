//! Durable storage: a JSON snapshot plus an append-only event log.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use thiserror::Error;

use crate::memory::Memory;

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Clone, Debug)]
pub struct Store {
    dir: PathBuf,
}

impl Store {
    pub fn new(dir: impl AsRef<Path>) -> Self {
        Self {
            dir: dir.as_ref().to_path_buf(),
        }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn state_path(&self) -> PathBuf {
        self.dir.join("state.json")
    }

    fn events_path(&self) -> PathBuf {
        self.dir.join("events.jsonl")
    }

    pub fn birth(&self) -> Result<Memory, StoreError> {
        fs::create_dir_all(&self.dir)?;
        let memory = Memory::default();
        self.save(&memory)?;
        self.append_event("birth", "empty memory")?;
        Ok(memory)
    }

    pub fn load(&self) -> Result<Memory, StoreError> {
        let raw = fs::read_to_string(self.state_path())?;
        Ok(serde_json::from_str(&raw)?)
    }

    pub fn load_or_birth(&self) -> Result<Memory, StoreError> {
        if self.state_path().exists() {
            self.load()
        } else {
            self.birth()
        }
    }

    pub fn save(&self, memory: &Memory) -> Result<(), StoreError> {
        fs::create_dir_all(&self.dir)?;
        let path = self.state_path();
        let tmp = self.dir.join("state.json.tmp");
        let raw = serde_json::to_string_pretty(memory)?;
        fs::write(&tmp, raw)?;
        fs::rename(tmp, path)?;
        Ok(())
    }

    pub fn append_event(&self, kind: &str, detail: &str) -> Result<(), StoreError> {
        fs::create_dir_all(&self.dir)?;
        let line = serde_json::json!({
            "at": std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
            "kind": kind,
            "detail": detail,
        });
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.events_path())?;
        writeln!(f, "{line}")?;
        Ok(())
    }
}
