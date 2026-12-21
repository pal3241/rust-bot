use crate::{config::Config,error::SenaError,memory::MemoryStore};use async_trait::async_trait;use reqwest::Client;use serde_json::{json,Value};use serenity::all::{ChannelId,Context,CreateMessage,GuildId,StickerId};use std::{collections::HashMap,sync::Arc};
pub struct ToolContext{pub discord:Context,pub channel:ChannelId,pub guild:Option<GuildId>,pub user:u64,pub config:Config}
#[async_trait]pub trait Tool:Send+Sync{fn name(&self)->&'static str;fn description(&self)->&'static str;fn schema(&self)->Value;async fn run(&self,c:&ToolContext,a:Value)->Result<String,SenaError>;}
pub struct ToolRegistry{map:HashMap<String,Arc<dyn Tool>>}
impl ToolRegistry{pub fn new(m:Arc<MemoryStore>,c:Config)->Self{let mut s=Self{map:HashMap::new()};s.register(Arc::new(GifSearch{key:c.tenor_api_key.clone()}));s.register(Arc::new(GifSend));s.register(Arc::new(StickerList));s.register(Arc::new(UseSticker));s.register(Arc::new(Remember{m:m.clone(),c:c.clone()}));s.register(Arc::new(Recall{m:m.clone(),c:c.clone()}));s.register(Arc::new(Forget{m,c}));s}pub fn register(&mut self,t:Arc<dyn Tool>){self.map.insert(t.name().into(),t);}pub fn schemas(&self)->Vec<Value>{self.map.values().map(|t|json!({"type":"function","function":{"name":t.name(),"description":t.description(),"parameters":t.schema()}})).collect()}pub async fn call(&self,n:&str,c:&ToolContext,a:Value)->Result<String,SenaError>{self.map.get(n).ok_or_else(||SenaError::Tool(format!("unknown tool {n}")))?.run(c,a).await}}
fn schema(p:Value,r:&[&str])->Value{json!({"type":"object","properties":p,"required":r,"additionalProperties":false})}
struct GifSearch{key:Option<String>}
#[async_trait]impl Tool for GifSearch{fn name(&self)->&'static str{"find_gif"}fn description(&self)->&'static str{"Search Tenor GIFs and return candidate URLs."}fn schema(&self)->Value{schema(json!({"query":{"type":"string"}}),&["query"])}async fn run(&self,_:&ToolContext,a:Value)->Result<String,SenaError>{let k=self.key.as_ref().ok_or_else(||SenaError::Tool("TENOR_API_KEY missing".into()))?;let q=a["query"].as_str().unwrap_or("");let v:Value=Client::new().get("https://tenor.googleapis.com/v2/search").query(&[("q",q),("key",k),("limit","5"),("contentfilter","high")]).send().await?.error_for_status()?.json().await?;let urls:Vec<String>=v["results"].as_array().into_iter().flatten().filter_map(|x|x["media_formats"]["gif"]["url"].as_str().map(str::to_owned)).take(5).collect();Ok(serde_json::to_string(&urls)?)}}
struct GifSend;
#[async_trait]impl Tool for GifSend{fn name(&self)->&'static str{"send_gif"}fn description(&self)->&'static str{"Send a Tenor GIF URL returned by find_gif."}fn schema(&self)->Value{schema(json!({"url":{"type":"string"}}),&["url"])}async fn run(&self,c:&ToolContext,a:Value)->Result<String,SenaError>{let u=a["url"].as_str().unwrap_or("");if !u.starts_with("https://")||!u.contains("tenor.com"){return Err(SenaError::Tool("only HTTPS Tenor URLs allowed".into()))}c.channel.say(&c.discord.http,u).await.map_err(|e|SenaError::Tool(e.to_string()))?;Ok("GIF sent".into())}}
struct StickerList;
#[async_trait]impl Tool for StickerList{fn name(&self)->&'static str{"list_stickers"}fn description(&self)->&'static str{"List stickers available in this server."}fn schema(&self)->Value{schema(json!({}),&[])}async fn run(&self,c:&ToolContext,_:Value)->Result<String,SenaError>{let g=c.guild.ok_or_else(||SenaError::Tool("server channel required".into()))?;let ss=c.discord.http.get_guild_stickers(g).await.map_err(|e|SenaError::Tool(e.to_string()))?;let v:Vec<Value>=ss.iter().map(|s|json!({"id":s.id.get().to_string(),"name":s.name,"description":s.description})).collect();Ok(serde_json::to_string(&v)?)}}
struct UseSticker;
#[async_trait]impl Tool for UseSticker{
 fn name(&self)->&'static str{"use_sticker"}
 fn description(&self)->&'static str{"Send a sticker from the current guild. Use list_stickers first to find a valid sticker ID."}
 fn schema(&self)->Value{schema(json!({"sticker_id":{"type":"string"}}),&["sticker_id"])}
 async fn run(&self,c:&ToolContext,a:Value)->Result<String,SenaError>{
  let g=c.guild.ok_or_else(||SenaError::Tool("stickers require a server channel".into()))?;
  let raw=a["sticker_id"].as_str().unwrap_or("");
  let id=raw.parse::<u64>().map_err(|_|SenaError::Tool("invalid sticker ID".into()))?;
  let stickers=c.discord.http.get_guild_stickers(g).await.map_err(|e|SenaError::Tool(e.to_string()))?;
  if !stickers.iter().any(|st|st.id.get()==id){return Err(SenaError::Tool("sticker is not available in this server".into()))}
  c.channel.send_message(&c.discord.http,CreateMessage::new().sticker_id(StickerId::new(id))).await.map_err(|e|SenaError::Tool(e.to_string()))?;
  Ok("Sticker sent.".into())
 }
}
struct Remember{m:Arc<MemoryStore>,c:Config}
#[async_trait]impl Tool for Remember{fn name(&self)->&'static str{"remember"}fn description(&self)->&'static str{"Save durable owner-only memory."}fn schema(&self)->Value{schema(json!({"content":{"type":"string"},"category":{"type":"string"}}),&["content","category"])}async fn run(&self,c:&ToolContext,a:Value)->Result<String,SenaError>{if self.c.owner_id!=Some(c.user){return Err(SenaError::Tool("owner-only".into()))}let v=a["content"].as_str().unwrap_or("").trim();if v.is_empty()||v.len()>1000{return Err(SenaError::Tool("content length invalid".into()))}self.m.remember(c.user,v,a["category"].as_str().unwrap_or("fact"))?;Ok("Memory saved".into())}}
struct Recall{m:Arc<MemoryStore>,c:Config}
#[async_trait]impl Tool for Recall{fn name(&self)->&'static str{"recall_memory"}fn description(&self)->&'static str{"Recall private owner memories."}fn schema(&self)->Value{schema(json!({"query":{"type":"string"}}),&["query"])}async fn run(&self,c:&ToolContext,a:Value)->Result<String,SenaError>{if self.c.owner_id!=Some(c.user){return Err(SenaError::Tool("owner-only".into()))}let v=self.m.recall(c.user,a["query"].as_str().unwrap_or(""))?;Ok(v.join("\n"))}}
struct Forget{m:Arc<MemoryStore>,c:Config}
#[async_trait]impl Tool for Forget{fn name(&self)->&'static str{"forget_memory"}fn description(&self)->&'static str{"Delete owner memories matching a keyword."}fn schema(&self)->Value{schema(json!({"query":{"type":"string"}}),&["query"])}async fn run(&self,c:&ToolContext,a:Value)->Result<String,SenaError>{if self.c.owner_id!=Some(c.user){return Err(SenaError::Tool("owner-only".into()))}let q=a["query"].as_str().unwrap_or("");if q.len()<3{return Err(SenaError::Tool("query too short".into()))}Ok(format!("Deleted {} memories",self.m.forget(c.user,q)?))}}
