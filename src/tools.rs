use crate::{config::Config,error::SenaError,memory::MemoryStore};use async_trait::async_trait;use reqwest::Client;use serde_json::{json,Value};use serenity::all::{ChannelId,Context,CreateAttachment,CreateMessage,EmojiId,GuildId,MessageId,ReactionType,StickerId};use std::{collections::HashMap,sync::{Arc,Mutex,OnceLock},time::{Duration,Instant}};
pub struct ToolContext{pub discord:Context,pub channel:ChannelId,pub guild:Option<GuildId>,pub user:u64,pub input:String}
#[async_trait]pub trait Tool:Send+Sync{fn name(&self)->&'static str;fn description(&self)->&'static str;fn schema(&self)->Value;async fn run(&self,c:&ToolContext,a:Value)->Result<String,SenaError>;}
pub struct ToolRegistry{map:HashMap<String,Arc<dyn Tool>>}
impl ToolRegistry{pub fn new(m:Arc<MemoryStore>,c:Config)->Self{let mut s=Self{map:HashMap::new()};s.register(Arc::new(GifSearch{key:c.klipy_api_key.clone()}));s.register(Arc::new(GifSend));s.register(Arc::new(StickerList));s.register(Arc::new(UseSticker));s.register(Arc::new(Remember{m:m.clone(),c:c.clone()}));s.register(Arc::new(Recall{m:m.clone(),c:c.clone()}));s.register(Arc::new(Forget{m,c}));s.register(Arc::new(GetTime));s.register(Arc::new(ReactMessage));s.register(Arc::new(UseEmoji));s.register(Arc::new(Math));s.register(Arc::new(ComplexSolve));s}pub fn register(&mut self,t:Arc<dyn Tool>){self.map.insert(t.name().into(),t);}pub fn schemas(&self)->Vec<Value>{self.map.values().map(|t|json!({"type":"function","function":{"name":t.name(),"description":t.description(),"parameters":t.schema()}})).collect()}pub async fn call(&self,n:&str,c:&ToolContext,a:Value)->Result<String,SenaError>{self.map.get(n).ok_or_else(||SenaError::Tool(format!("unknown tool {n}")))?.run(c,a).await}}

fn valid_klipy_url(raw:&str)->bool{
 let Ok(url)=reqwest::Url::parse(raw) else{return false};
 if url.scheme()!="https"{return false;}
 matches!(url.host_str(),Some("klipy.com"|"www.klipy.com"|"klipy.net"|"www.klipy.net"))
 || url.host_str().is_some_and(|h|h.ends_with(".klipy.com")||h.ends_with(".klipy.net"))
}
fn enforce_asset_cooldown(channel:u64,kind:&str,asset:&str,channel_secs:u64,asset_secs:u64)->Result<(),SenaError>{
 static LAST:OnceLock<Mutex<HashMap<(u64,String),Instant>>>=OnceLock::new();
 let mut last=LAST.get_or_init(||Mutex::new(HashMap::new())).lock().unwrap_or_else(|e|e.into_inner());
 let now=Instant::now();let channel_key=(channel,format!("{kind}:channel"));let asset_key=(channel,format!("{kind}:{asset}"));
 if last.get(&channel_key).is_some_and(|t|now.duration_since(*t)<Duration::from_secs(channel_secs)){
  return Err(SenaError::Tool(format!("{kind} channel cooldown is active")));
 }
 if last.get(&asset_key).is_some_and(|t|now.duration_since(*t)<Duration::from_secs(asset_secs)){
  return Err(SenaError::Tool(format!("{kind} asset cooldown is active")));
 }
 last.insert(channel_key,now);last.insert(asset_key,now);Ok(())
}

fn schema(p:Value,r:&[&str])->Value{json!({"type":"object","properties":p,"required":r,"additionalProperties":false})}
struct GifSearch{key:Option<String>}
#[async_trait]impl Tool for GifSearch{
 fn name(&self)->&'static str{"find_gif"}
 fn description(&self)->&'static str{"Search KLIPY for GIFs. Pass a selected media URL to send_gif; never show raw media URLs or KLIPY webpage links to the user. Use plain-text attribution only."}
 fn schema(&self)->Value{schema(json!({"query":{"type":"string"}}),&["query"])}
 async fn run(&self,_:&ToolContext,a:Value)->Result<String,SenaError>{
  let key=self.key.as_ref().ok_or_else(||SenaError::Tool("KLIPY_API_KEY missing".into()))?;
  let q=a["query"].as_str().unwrap_or("").trim();
  if q.is_empty(){return Err(SenaError::Tool("GIF search query is empty".into()))}
  let endpoint=format!("https://api.klipy.com/api/v1/{}/gifs/search",key);
  let response=Client::new().get(endpoint)
   .query(&[("q",q),("page","1"),("per_page","5"),("locale","id_ID")])
   .send().await.map_err(|e|SenaError::Tool(format!("KLIPY request failed: {}",e.without_url())))?;
  let status=response.status();
  let raw=response.text().await.map_err(|e|SenaError::Tool(format!("KLIPY response read failed: {}",e.without_url())))?;
  let body:Value=serde_json::from_str(&raw).map_err(|e|{
   let preview:String=raw.chars().take(800).collect();
   SenaError::Tool(format!("KLIPY HTTP {status}: invalid JSON response: {e}; body: {preview}"))
  })?;
  if !status.is_success(){return Err(SenaError::Tool(format!("KLIPY HTTP {status}: {}",body.get("message").or_else(||body.get("error")).unwrap_or(&body))))}
  let items=body["data"].as_array().or_else(||body["results"].as_array())
   .ok_or_else(||SenaError::Tool(format!("unexpected KLIPY response: {}",body)))?;
  let mut urls=Vec::new();
  for item in items{
   if let Some(url)=find_klipy_media_url(item){
    if !urls.contains(&url){urls.push(url);}
   }
   if urls.len()>=5{break;}
  }
  if urls.is_empty(){return Err(SenaError::Tool("KLIPY returned no usable GIF media URLs".into()))}
  Ok(format!("{}\nAttribution: Search KLIPY (https://klipy.com)",serde_json::to_string(&urls)?))
 }
}
fn find_klipy_media_url(v:&Value)->Option<String>{
 for path in [
  &["file","hd","gif","url"][..],&["file","md","gif","url"],&["file","sm","gif","url"],
  &["media_formats","gif","url"],&["gif","url"],&["url"],&["src"]
 ]{
  let mut node=Some(v);
  for key in path{node=node.and_then(|value|value.get(*key));}
  if let Some(url)=node.and_then(Value::as_str){
   if valid_klipy_url(url){return Some(url.to_owned())}
  }
 }
 find_klipy_media_url_in_children(v)
}
fn find_klipy_media_url_in_children(v:&Value)->Option<String>{
 match v{
  Value::Object(map)=>{
   for (key,value) in map{
    if matches!(key.as_str(),"url"|"src"|"gif_url"|"media_url"){
     if let Some(url)=value.as_str(){
      if valid_klipy_url(url){return Some(url.to_owned())}
     }
    }
    if let Some(found)=find_klipy_media_url_in_children(value){return Some(found)}
   }
   None
  },
  Value::Array(items)=>items.iter().find_map(find_klipy_media_url_in_children),
  _=>None
 }
}
struct GifSend;
#[async_trait]impl Tool for GifSend{
 fn name(&self)->&'static str{"send_gif"}
 fn description(&self)->&'static str{"Upload the actual KLIPY GIF as a Discord attachment. Never post its media URL or a KLIPY webpage link. Include plain-text attribution: GIF via KLIPY."}
 fn schema(&self)->Value{schema(json!({"url":{"type":"string"}}),&["url"])}
 async fn run(&self,c:&ToolContext,a:Value)->Result<String,SenaError>{
  let u=a["url"].as_str().unwrap_or("");
  if !valid_klipy_url(u){return Err(SenaError::Tool("only HTTPS KLIPY media URLs are allowed".into()))}
  enforce_asset_cooldown(c.channel.get(),"gif",u,30,180)?;
  let response=Client::new().get(u).timeout(Duration::from_secs(30)).send().await
   .map_err(|e|SenaError::Tool(format!("KLIPY GIF download failed: {}",e.without_url())))?;
  let status=response.status();
  if !status.is_success(){return Err(SenaError::Tool(format!("KLIPY GIF download returned HTTP {status}")))}
  let bytes=response.bytes().await.map_err(|e|SenaError::Tool(format!("KLIPY GIF body read failed: {}",e.without_url())))?;
  if bytes.is_empty()||bytes.len()>8*1024*1024{return Err(SenaError::Tool("GIF file is empty or exceeds the 8 MiB upload limit".into()))}
  let attachment=CreateAttachment::bytes(bytes,"sena.gif");
  c.channel.send_message(&c.discord.http,CreateMessage::new().content("GIF via KLIPY").add_file(attachment)).await
   .map_err(|e|SenaError::Tool(format!("Discord GIF upload failed: {e}")))?;
  Ok("GIF uploaded directly as a Discord attachment with KLIPY attribution. No URL was posted.".into())
 }
}}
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
  enforce_asset_cooldown(c.channel.get(),"sticker",&id.to_string(),15,120)?;
  c.channel.send_message(&c.discord.http,CreateMessage::new().sticker_id(StickerId::new(id))).await.map_err(|e|SenaError::Tool(e.to_string()))?;
  Ok("Sticker sent.".into())
 }
}
struct Remember{m:Arc<MemoryStore>,c:Config}
#[async_trait]impl Tool for Remember{fn name(&self)->&'static str{"remember"}fn description(&self)->&'static str{"Save durable owner-only memory."}fn schema(&self)->Value{schema(json!({"content":{"type":"string"},"category":{"type":"string"}}),&["content","category"])}async fn run(&self,c:&ToolContext,a:Value)->Result<String,SenaError>{if self.c.owner_id!=Some(c.user){return Err(SenaError::Tool("owner-only".into()))}let v=a["content"].as_str().unwrap_or("").trim();if v.is_empty()||v.len()>1000{return Err(SenaError::Tool("content length invalid".into()))}self.m.remember(c.user,v,a["category"].as_str().unwrap_or("fact")).await?;Ok("Memory saved".into())}}
struct Recall{m:Arc<MemoryStore>,c:Config}
#[async_trait]impl Tool for Recall{fn name(&self)->&'static str{"recall_memory"}fn description(&self)->&'static str{"Recall private owner memories."}fn schema(&self)->Value{schema(json!({"query":{"type":"string"}}),&["query"])}async fn run(&self,c:&ToolContext,a:Value)->Result<String,SenaError>{if self.c.owner_id!=Some(c.user){return Err(SenaError::Tool("owner-only".into()))}let v=self.m.recall(c.user,a["query"].as_str().unwrap_or("")).await?;Ok(v.join("\n"))}}
struct Forget{m:Arc<MemoryStore>,c:Config}
#[async_trait]impl Tool for Forget{fn name(&self)->&'static str{"forget_memory"}fn description(&self)->&'static str{"Soft-delete matching owner memories only after the user explicitly confirms by saying konfirmasi hapus or confirm delete in the current message."}fn schema(&self)->Value{schema(json!({"query":{"type":"string"}}),&["query"])}async fn run(&self,c:&ToolContext,a:Value)->Result<String,SenaError>{if self.c.owner_id!=Some(c.user){return Err(SenaError::Tool("owner-only".into()))}let confirmation=c.input.to_lowercase();if !confirmation.contains("konfirmasi hapus")&&!confirmation.contains("confirm delete"){return Err(SenaError::Tool("confirmation required; ask the owner to reply with konfirmasi hapus before deleting memory".into()))}let q=a["query"].as_str().unwrap_or("");if q.len()<3{return Err(SenaError::Tool("query too short".into()))}Ok(format!("Deleted {} memories",self.m.forget(c.user,q).await?))}}

struct GetTime;
#[async_trait]impl Tool for GetTime{
 fn name(&self)->&'static str{"get_time"}
 fn description(&self)->&'static str{"Get the current date and time in Asia/Jakarta (WIB)."}
 fn schema(&self)->Value{schema(json!({}),&[])}
 async fn run(&self,_:&ToolContext,_:Value)->Result<String,SenaError>{
  Ok(chrono::Utc::now().with_timezone(&chrono_tz::Asia::Jakarta).format("%Y-%m-%d %H:%M:%S WIB").to_string())
 }
}
struct ReactMessage;
#[async_trait]impl Tool for ReactMessage{
 fn name(&self)->&'static str{"react_message"}
 fn description(&self)->&'static str{"React to a message in this channel using a Unicode emoji or a custom emoji mention such as <:name:123>."}
 fn schema(&self)->Value{schema(json!({"message_id":{"type":"string"},"emoji":{"type":"string"}}),&["message_id","emoji"])}
 async fn run(&self,c:&ToolContext,a:Value)->Result<String,SenaError>{
  let raw_id=a["message_id"].as_str().unwrap_or("");
  let id=raw_id.parse::<u64>().map_err(|_|SenaError::Tool("invalid message ID".into()))?;
  let raw=a["emoji"].as_str().unwrap_or("").trim();
  if raw.is_empty()||raw.len()>128{return Err(SenaError::Tool("invalid emoji".into()))}
  let reaction=if raw.starts_with("<:")||raw.starts_with("<a:"){
   let animated=raw.starts_with("<a:");
   let parts:Vec<&str>=raw.trim_start_matches('<').trim_end_matches('>').split(':').collect();
   if parts.len()!=3 || (parts[0]!="a"&&parts[0]!="") || parts[1].is_empty(){
    return Err(SenaError::Tool("custom emoji must look like <:name:id> or <a:name:id>".into()))
   }
   let emoji_id=parts[2].parse::<u64>().map_err(|_|SenaError::Tool("invalid custom emoji ID".into()))?;
   ReactionType::Custom{id:EmojiId::new(emoji_id),name:Some(parts[1].to_owned()),animated}
  }else{
   if raw.chars().any(char::is_control){return Err(SenaError::Tool("invalid Unicode emoji".into()))}
   ReactionType::Unicode(raw.to_owned())
  };
  let target=c.channel.message(&c.discord.http,MessageId::new(id)).await.map_err(|e|SenaError::Tool(format!("cannot access target message: {e}")))?;
  target.react(&c.discord.http,reaction).await.map_err(|e|SenaError::Tool(format!("reaction failed: {e}")))?;
  Ok("Reaction added.".into())
 }
}

struct Math;
#[async_trait]impl Tool for Math{
 fn name(&self)->&'static str{"math"}
 fn description(&self)->&'static str{"Evaluate a safe mathematical expression exactly with a deterministic parser. Supports arithmetic + - * / %, powers ^, parentheses, constants pi/e/tau, common functions sin/cos/tan/sqrt/abs/ln/log10/exp/floor/ceil/round, sin_deg/cos_deg/tan_deg, percent(value, percentage), factorial(n), min2(a,b), and max2(a,b). Trigonometric default functions use radians; *_deg functions use degrees."}
 fn schema(&self)->Value{schema(json!({"expression":{"type":"string","minLength":1,"maxLength":512,"description":"A mathematical expression, e.g. (125 * 48) / 6, sqrt(144), percent(250, 15), or sin_deg(30)."}}),&["expression"])}
 async fn run(&self,_:&ToolContext,a:Value)->Result<String,SenaError>{
  let expression=a["expression"].as_str().unwrap_or("");
  crate::math::evaluate(expression).map_err(SenaError::Tool)
 }
}


struct ComplexSolve;
#[async_trait]impl Tool for ComplexSolve{
 fn name(&self)->&'static str{"complex_solve"}
 fn description(&self)->&'static str{"Solve a complex-number square-root problem. Supply the real and imaginary components of z = x + yi. Returns both roots and verifies them by squaring. Example z = -5 - 12i: real=-5, imaginary=-12."}
 fn schema(&self)->Value{schema(json!({
  "operation":{"type":"string","enum":["square_root"],"description":"Currently supports square_root."},
  "real":{"type":"number","description":"Real component x of z = x + yi."},
  "imaginary":{"type":"number","description":"Imaginary component y of z = x + yi."}
 }),&["operation","real","imaginary"])}
 async fn run(&self,_:&ToolContext,a:Value)->Result<String,SenaError>{
  if a["operation"].as_str()!=Some("square_root"){return Err(SenaError::Tool("unsupported complex operation".into()))}
  let real=a["real"].as_f64().ok_or_else(||SenaError::Tool("real must be a number".into()))?;
  let imaginary=a["imaginary"].as_f64().ok_or_else(||SenaError::Tool("imaginary must be a number".into()))?;
  let roots=crate::math::complex_square_roots(real,imaginary).map_err(SenaError::Tool)?;
  Ok(json!({
   "input":{"real":real,"imaginary":imaginary},
   "roots":[{"real":roots[0].0,"imaginary":roots[0].1},{"real":roots[1].0,"imaginary":roots[1].1}],
   "verified":true,
   "verification":"Both returned roots were squared and compared with the input within a scale-aware floating-point tolerance."
  }).to_string())
 }
}

struct UseEmoji;
#[async_trait]impl Tool for UseEmoji{
 fn name(&self)->&'static str{"use_emoji"}
 fn description(&self)->&'static str{"Choose a safe emoji from Sena's expression catalog based on emotion, intent, and intensity."}
 fn schema(&self)->Value{schema(json!({"emotion":{"type":"string"},"intent":{"type":"string"},"intensity":{"type":"number","minimum":0,"maximum":1}}),&["emotion","intent","intensity"])}
 async fn run(&self,_:&ToolContext,a:Value)->Result<String,SenaError>{
  let emotion=a["emotion"].as_str().unwrap_or("");let intent=a["intent"].as_str().unwrap_or("");
  let intensity=a["intensity"].as_f64().unwrap_or(0.5) as f32;
  crate::expression::select_emoji(emotion,intent,intensity).ok_or_else(||SenaError::Tool("no safe expression matched that emotion and intent".into()))
 }
}

#[cfg(test)]
mod tests{
 use super::{valid_klipy_url,enforce_asset_cooldown};
 #[test]
 fn rejects_lookalike_klipy_hosts(){
  assert!(valid_klipy_url("https://media.klipy.com/example.gif"));
  assert!(!valid_klipy_url("https://klipy.com.attacker.invalid/example.gif"));
  assert!(!valid_klipy_url("http://klipy.com/example.gif"));
 }
 #[test]
 fn enforces_channel_and_asset_cooldowns(){
  let channel=987654321;
  assert!(enforce_asset_cooldown(channel,"test","asset-a",30,180).is_ok());
  assert!(enforce_asset_cooldown(channel,"test","asset-b",30,180).is_err());
 }
}
