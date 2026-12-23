use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

pub const MAX_UNPINNED: usize = 100;
pub const MAX_ENTRY_BYTES: usize = 256 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipEntry {
    pub id: u64,
    pub text: String,
    pub pinned: bool,
    pub timestamp: i64,
}

impl ClipEntry {
    pub fn relative_time(&self) -> String {
        let now = Local::now().timestamp();
        let diff = (now - self.timestamp).max(0);
        if diff < 60 {
            "ahora".to_string()
        } else if diff < 3600 {
            format!("{}m", diff / 60)
        } else if diff < 86_400 {
            format!("{}h", diff / 3600)
        } else {
            DateTime::from_timestamp(self.timestamp, 0)
                .map(|dt| dt.with_timezone(&Local).format("%d/%m").to_string())
                .unwrap_or_else(|| "antes".to_string())
        }
    }

    pub fn preview(&self, max_chars: usize) -> String {
        let single = self
            .text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect::<Vec<_>>()
            .join(" ↵ ");
        let mut chars = single.chars();
        let head: String = chars.by_ref().take(max_chars).collect();
        if chars.next().is_some() {
            format!("{}…", head)
        } else {
            head
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ClipStore {
    pub next_id: u64,
    pub entries: Vec<ClipEntry>,
}

impl ClipStore {
    pub fn data_path() -> PathBuf {
        let base = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("clipdeck").join("history.json")
    }

    pub fn load() -> Self {
        let path = Self::data_path();
        let Ok(raw) = fs::read_to_string(&path) else {
            return Self {
                next_id: 1,
                entries: Vec::new(),
            };
        };
        let mut store: Self = serde_json::from_str(&raw).unwrap_or_else(|_| Self {
            next_id: 1,
            entries: Vec::new(),
        });
        if store.next_id == 0 {
            store.next_id = store.entries.iter().map(|e| e.id).max().unwrap_or(0) + 1;
        }
        store
    }

    pub fn save(&self) -> std::io::Result<()> {
        let path = Self::data_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension("json.tmp");
        let data = serde_json::to_vec(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        fs::write(&tmp, data)?;
        fs::rename(&tmp, &path)?;
        Ok(())
    }

    /// Inserts or promotes an entry. Returns true if the store changed.
    pub fn push_text(&mut self, raw: &str) -> bool {
        if raw.trim().is_empty() || raw.len() > MAX_ENTRY_BYTES {
            return false;
        }
        let now = Local::now().timestamp();
        if let Some(pos) = self.entries.iter().position(|e| e.text == raw) {
            let mut entry = self.entries.remove(pos);
            entry.timestamp = now;
            self.entries.insert(0, entry);
        } else {
            let entry = ClipEntry {
                id: self.next_id,
                text: raw.to_string(),
                pinned: false,
                timestamp: now,
            };
            self.next_id += 1;
            self.entries.insert(0, entry);
        }
        self.trim_unpinned();
        true
    }

    pub fn toggle_pin(&mut self, id: u64) -> bool {
        if let Some(entry) = self.entries.iter_mut().find(|e| e.id == id) {
            entry.pinned = !entry.pinned;
            return true;
        }
        false
    }

    pub fn remove(&mut self, id: u64) -> bool {
        let before = self.entries.len();
        self.entries.retain(|e| e.id != id);
        self.entries.len() != before
    }

    pub fn clear_unpinned(&mut self) -> bool {
        let before = self.entries.len();
        self.entries.retain(|e| e.pinned);
        self.entries.len() != before
    }

    pub fn ordered_filtered(&self, query: &str) -> Vec<&ClipEntry> {
        let q = query.trim().to_lowercase();
        let mut pinned = Vec::new();
        let mut regular = Vec::new();
        for entry in &self.entries {
            if !q.is_empty() && !entry.text.to_lowercase().contains(&q) {
                continue;
            }
            if entry.pinned {
                pinned.push(entry);
            } else {
                regular.push(entry);
            }
        }
        pinned.extend(regular);
        pinned
    }

    fn trim_unpinned(&mut self) {
        let mut unpinned_seen = 0;
        self.entries.retain(|e| {
            if e.pinned {
                true
            } else {
                unpinned_seen += 1;
                unpinned_seen <= MAX_UNPINNED
            }
        });
    }
}
