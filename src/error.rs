use thiserror::Error;
#[derive(Debug,Error)]
pub enum SenaError{
 #[error("configuration: {0}")] Config(String),
 #[error("http: {0}")] Http(#[from] reqwest::Error),
 #[error("database: {0}")] Database(#[from] rusqlite::Error),
 #[error("json: {0}")] Json(#[from] serde_json::Error),
 #[error("provider: {0}")] Provider(String),
 #[error("tool: {0}")] Tool(String),
}
