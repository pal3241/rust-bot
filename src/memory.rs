use crate::error::SenaError;
use rusqlite::{params,Connection};use std::{fs,path::Path,sync::Mutex};
pub struct MemoryStore{db:Mutex<Connection>}
impl MemoryStore{
 pub fn open(path:&str)->Result<Self,SenaError>{if let Some(p)=Path::new(path).parent(){if !p.as_os_str().is_empty(){fs::create_dir_all(p).map_err(|e|SenaError::Config(e.to_string()))?;}}
 let db=Connection::open(path)?;db.execute_batch("PRAGMA journal_mode=WAL; CREATE TABLE IF NOT EXISTS messages(id INTEGER PRIMARY KEY,channel_id TEXT,user_id TEXT,username TEXT,role TEXT,content TEXT,created_at TEXT DEFAULT CURRENT_TIMESTAMP); CREATE INDEX IF NOT EXISTS idx_msg ON messages(channel_id,id DESC); CREATE TABLE IF NOT EXISTS memories(id INTEGER PRIMARY KEY,owner_id TEXT,content TEXT,category TEXT,created_at TEXT DEFAULT CURRENT_TIMESTAMP); CREATE INDEX IF NOT EXISTS idx_mem ON memories(owner_id,id DESC);")?;Ok(Self{db:Mutex::new(db)})}
 pub fn add_message(&self,ch:u64,u:u64,n:&str,r:&str,c:&str)->Result<(),SenaError>{self.db.lock().unwrap().execute("INSERT INTO messages(channel_id,user_id,username,role,content) VALUES(?1,?2,?3,?4,?5)",params![ch.to_string(),u.to_string(),n,r,c])?;Ok(())}
 pub fn history(&self,ch:u64,user:u64)->Result<Vec<(String,String)>,SenaError>{let db=self.db.lock().unwrap();let mut s=db.prepare("SELECT role,content FROM (SELECT role,content,id FROM messages WHERE channel_id=?1 AND user_id=?2 ORDER BY id DESC LIMIT 12) ORDER BY id ASC")?;let rows=s.query_map(params![ch.to_string(),user.to_string()],|r|Ok((r.get(0)?,r.get(1)?)))?;Ok(rows.collect::<Result<Vec<_>,_>>()?)}
 pub fn remember(&self,u:u64,c:&str,k:&str)->Result<(),SenaError>{self.db.lock().unwrap().execute("INSERT INTO memories(owner_id,content,category) VALUES(?1,?2,?3)",params![u.to_string(),c,k])?;Ok(())}
 pub fn recall(&self,u:u64,q:&str)->Result<Vec<String>,SenaError>{let db=self.db.lock().unwrap();let mut s=db.prepare("SELECT content FROM memories WHERE owner_id=?1 AND (?2='' OR content LIKE ?2) ORDER BY id DESC LIMIT 5")?;let p=format!("%{q}%");let rows=s.query_map(params![u.to_string(),if q.is_empty(){String::new()}else{p}],|r|r.get(0))?;Ok(rows.collect::<Result<Vec<_>,_>>()?)}
 pub fn forget(&self,u:u64,q:&str)->Result<usize,SenaError>{Ok(self.db.lock().unwrap().execute("DELETE FROM memories WHERE owner_id=?1 AND content LIKE ?2",params![u.to_string(),format!("%{q}%")])?)}
}
