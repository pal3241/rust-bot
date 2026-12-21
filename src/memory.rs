use crate::error::SenaError;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::Mutex,
};

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct MemoryData {
    messages: Vec<MessageRecord>,
    memories: Vec<MemoryRecord>,
}

#[derive(Clone, Serialize, Deserialize)]
struct MessageRecord {
    channel_id: u64,
    user_id: u64,
    username: String,
    role: String,
    content: String,
}

#[derive(Clone, Serialize, Deserialize)]
struct MemoryRecord {
    owner_id: u64,
    content: String,
    category: String,
}

pub struct MemoryStore {
    path: PathBuf,
    data: Mutex<MemoryData>,
}

impl MemoryStore {
    pub fn open(path: &str) -> Result<Self, SenaError> {
        let path = PathBuf::from(path);
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }

        let data = if path.exists() {
            let contents = fs::read_to_string(&path)?;
            serde_json::from_str(&contents)?
        } else {
            let data = MemoryData::default();
            Self::persist(&path, &data)?;
            data
        };

        Ok(Self {
            path,
            data: Mutex::new(data),
        })
    }

    pub fn add_message(
        &self,
        channel_id: u64,
        user_id: u64,
        username: &str,
        role: &str,
        content: &str,
    ) -> Result<(), SenaError> {
        let mut current = self.data.lock().unwrap();
        let mut next = current.clone();
        next.messages.push(MessageRecord {
            channel_id,
            user_id,
            username: username.to_owned(),
            role: role.to_owned(),
            content: content.to_owned(),
        });
        Self::persist(&self.path, &next)?;
        *current = next;
        Ok(())
    }

    pub fn history(
        &self,
        channel_id: u64,
        user_id: u64,
    ) -> Result<Vec<(String, String)>, SenaError> {
        let data = self.data.lock().unwrap();
        let mut messages: Vec<_> = data
            .messages
            .iter()
            .filter(|message| {
                message.channel_id == channel_id && message.user_id == user_id
            })
            .rev()
            .take(12)
            .collect();
        messages.reverse();

        Ok(messages
            .into_iter()
            .map(|message| (message.role.clone(), message.content.clone()))
            .collect())
    }

    pub fn remember(
        &self,
        owner_id: u64,
        content: &str,
        category: &str,
    ) -> Result<(), SenaError> {
        let mut current = self.data.lock().unwrap();
        let mut next = current.clone();
        next.memories.push(MemoryRecord {
            owner_id,
            content: content.to_owned(),
            category: category.to_owned(),
        });
        Self::persist(&self.path, &next)?;
        *current = next;
        Ok(())
    }

    pub fn recall(&self, owner_id: u64, query: &str) -> Result<Vec<String>, SenaError> {
        let data = self.data.lock().unwrap();
        let query = query.to_lowercase();

        Ok(data
            .memories
            .iter()
            .rev()
            .filter(|memory| {
                memory.owner_id == owner_id
                    && (query.is_empty() || memory.content.to_lowercase().contains(&query))
            })
            .take(5)
            .map(|memory| memory.content.clone())
            .collect())
    }

    pub fn forget(&self, owner_id: u64, query: &str) -> Result<usize, SenaError> {
        let mut current = self.data.lock().unwrap();
        let mut next = current.clone();
        let previous_len = next.memories.len();
        next.memories.retain(|memory| {
            memory.owner_id != owner_id
                || !memory.content.to_lowercase().contains(&query.to_lowercase())
        });
        let deleted = previous_len - next.memories.len();

        if deleted > 0 {
            Self::persist(&self.path, &next)?;
            *current = next;
        }

        Ok(deleted)
    }

    fn persist(path: &Path, data: &MemoryData) -> Result<(), SenaError> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }

        let temporary_path = path.with_extension("json.tmp");
        let serialized = serde_json::to_vec_pretty(data)?;
        let mut file = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(&temporary_path)?;
        file.write_all(&serialized)?;
        file.sync_all()?;
        drop(file);

        fs::rename(&temporary_path, path)?;
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                if let Ok(directory) = File::open(parent) {
                    let _ = directory.sync_all();
                }
            }
        }

        Ok(())
    }
}
