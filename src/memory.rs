use crate::error::SenaError;
use rusqlite::{params, Connection};
use std::{fs, path::PathBuf};

pub struct MemoryStore { path: PathBuf }

impl MemoryStore {
    pub fn open(path: &str) -> Result<Self, SenaError> {
        let path = PathBuf::from(path);
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() { fs::create_dir_all(parent)?; }
        }
        let store = Self { path };
        store.with_db(|db| {
            db.execute_batch("PRAGMA journal_mode=WAL;
                PRAGMA foreign_keys=ON;
                CREATE TABLE IF NOT EXISTS messages (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    channel_id TEXT NOT NULL,
                    user_id TEXT NOT NULL,
                    username TEXT NOT NULL,
                    role TEXT NOT NULL,
                    content TEXT NOT NULL,
                    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
                );
                CREATE INDEX IF NOT EXISTS idx_messages_channel_user_id
                    ON messages(channel_id, user_id, id);
                CREATE TABLE IF NOT EXISTS memories (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    owner_id TEXT NOT NULL,
                    category TEXT NOT NULL DEFAULT 'fact',
                    content TEXT NOT NULL,
                    normalized_content TEXT NOT NULL,
                    importance REAL NOT NULL DEFAULT 0.5,
                    confidence REAL NOT NULL DEFAULT 1.0,
                    source TEXT NOT NULL DEFAULT 'explicit',
                    visibility TEXT NOT NULL DEFAULT 'private',
                    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
                    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
                    last_accessed_at TEXT,
                    access_count INTEGER NOT NULL DEFAULT 0,
                    active INTEGER NOT NULL DEFAULT 1,
                    pinned INTEGER NOT NULL DEFAULT 0
                );
                CREATE INDEX IF NOT EXISTS idx_memories_owner_active
                    ON memories(owner_id, active, id);")?;
            Ok(())
        })?;
        Ok(store)
    }

    fn with_db<T: Send + 'static>(&self, f: impl FnOnce(&Connection) -> Result<T, SenaError> + Send + 'static) -> Result<T, SenaError> {
        let path = self.path.clone();
        tokio::task::block_in_place(|| {
            let db = Connection::open(path)?;
            db.busy_timeout(std::time::Duration::from_secs(5))?;
            f(&db)
        })
    }

    pub async fn add_message(&self, channel_id:u64, user_id:u64, username:&str, role:&str, content:&str) -> Result<(),SenaError> {
        let path=self.path.clone(); let username=username.to_owned(); let role=role.to_owned(); let content=content.to_owned();
        tokio::task::spawn_blocking(move || {
            let db=Connection::open(path)?; db.busy_timeout(std::time::Duration::from_secs(5))?;
            db.execute("INSERT INTO messages(channel_id,user_id,username,role,content) VALUES(?1,?2,?3,?4,?5)",
                params![channel_id.to_string(),user_id.to_string(),username,role,content])?;
            db.execute("DELETE FROM messages WHERE channel_id=?1 AND user_id=?2 AND id NOT IN
                (SELECT id FROM messages WHERE channel_id=?1 AND user_id=?2 ORDER BY id DESC LIMIT 100)",
                params![channel_id.to_string(),user_id.to_string()])?;
            Ok::<_,SenaError>(())
        }).await.map_err(|e|SenaError::Tool(format!("memory worker failed: {e}")))?
    }

    pub async fn history(&self, channel_id:u64, user_id:u64) -> Result<Vec<(String,String)>,SenaError> {
        let path=self.path.clone();
        tokio::task::spawn_blocking(move || {
            let db=Connection::open(path)?;
            let mut stmt=db.prepare("SELECT role,content FROM messages WHERE channel_id=?1 AND user_id=?2 ORDER BY id DESC LIMIT 12")?;
            let mut rows=stmt.query(params![channel_id.to_string(),user_id.to_string()])?;
            let mut out=Vec::new();
            while let Some(row)=rows.next()? { out.push((row.get(0)?,row.get(1)?)); }
            out.reverse(); Ok::<_,SenaError>(out)
        }).await.map_err(|e|SenaError::Tool(format!("memory worker failed: {e}")))?
    }

    pub async fn remember(&self, owner_id:u64, content:&str, category:&str) -> Result<(),SenaError> {
        let path=self.path.clone(); let content=content.trim().to_owned(); let category=category.to_owned();
        let normalized=content.to_lowercase();
        tokio::task::spawn_blocking(move || {
            let db=Connection::open(path)?;
            db.execute("INSERT INTO memories(owner_id,category,content,normalized_content) VALUES(?1,?2,?3,?4)",
                params![owner_id.to_string(),category,content,normalized])?;
            Ok::<_,SenaError>(())
        }).await.map_err(|e|SenaError::Tool(format!("memory worker failed: {e}")))?
    }

    pub async fn recall(&self, owner_id:u64, query:&str) -> Result<Vec<String>,SenaError> {
        let path=self.path.clone(); let query=query.to_lowercase();
        tokio::task::spawn_blocking(move || {
            let db=Connection::open(path)?;
            let mut stmt=db.prepare("SELECT id,content FROM memories WHERE owner_id=?1 AND active=1 AND (?2='' OR normalized_content LIKE '%'||?2||'%') ORDER BY pinned DESC, importance DESC, id DESC LIMIT 5")?;
            let rows=stmt.query_map(params![owner_id.to_string(),query],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,String>(1)?)))?;
            let mut out=Vec::new();
            for row in rows { let (id,content)=row?; db.execute("UPDATE memories SET access_count=access_count+1,last_accessed_at=strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE id=?1",[id])?; out.push(content); }
            Ok::<_,SenaError>(out)
        }).await.map_err(|e|SenaError::Tool(format!("memory worker failed: {e}")))?
    }

    pub async fn forget(&self, owner_id:u64, query:&str) -> Result<usize,SenaError> {
        let path=self.path.clone(); let query=query.trim().to_lowercase();
        if query.chars().count()<3 { return Err(SenaError::Tool("query too short".into())); }
        tokio::task::spawn_blocking(move || {
            let db=Connection::open(path)?;
            let changed=db.execute("UPDATE memories SET active=0,updated_at=strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE owner_id=?1 AND active=1 AND normalized_content LIKE '%'||?2||'%'",params![owner_id.to_string(),query])?;
            Ok::<_,SenaError>(changed)
        }).await.map_err(|e|SenaError::Tool(format!("memory worker failed: {e}")))?
    }
}

#[cfg(test)]
mod tests {
 use super::MemoryStore;
 use std::{fs,time::{SystemTime,UNIX_EPOCH}};
 fn temp_db()->String{
  let n=SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
  std::env::temp_dir().join(format!("sena-memory-{n}.sqlite")).to_string_lossy().into_owned()
 }
 #[tokio::test(flavor="multi_thread")]
 async fn stores_bounded_history_and_soft_deletes_owner_memory(){
  let path=temp_db();let store=MemoryStore::open(&path).unwrap();
  store.remember(42,"prefers concise Indonesian replies","preference").await.unwrap();
  assert_eq!(store.recall(42,"Indonesian").await.unwrap().len(),1);
  assert_eq!(store.forget(42,"Indonesian").await.unwrap(),1);
  assert!(store.recall(42,"").await.unwrap().is_empty());
  for i in 0..15 {store.add_message(7,42,"tester","user",&format!("message-{i}")).await.unwrap();}
  let history=store.history(7,42).await.unwrap();
  assert_eq!(history.len(),12);
  assert_eq!(history.first().unwrap().1,"message-3");
  drop(store);
  let _=fs::remove_file(&path);let _=fs::remove_file(format!("{path}-wal"));let _=fs::remove_file(format!("{path}-shm"));
 }
 #[tokio::test(flavor="multi_thread")]
 async fn owner_memory_isolation_is_enforced(){
  let path=temp_db();let store=MemoryStore::open(&path).unwrap();
  store.remember(42,"private note","fact").await.unwrap();
  assert!(store.recall(99,"").await.unwrap().is_empty());
  drop(store);let _=fs::remove_file(&path);
 }
}
