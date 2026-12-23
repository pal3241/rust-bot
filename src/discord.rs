use crate::{agent::Agent,config::Config};
use serenity::{all::{Context,EventHandler,Message,Ready},async_trait};
use std::{collections::HashMap,sync::{Arc,Mutex},time::{SystemTime,UNIX_EPOCH}};
use tracing::{error,info};

const SESSION_TTL_SECS:u64=10*60;
struct Session{user_id:u64,expires_at:u64,quiet:bool}
pub struct Handler{agent:Arc<Agent>,_cfg:Config,sessions:Mutex<HashMap<u64,Session>>}
impl Handler{
 pub fn new(agent:Arc<Agent>,cfg:Config)->Self{Self{agent,_cfg:cfg,sessions:Mutex::new(HashMap::new())}}
}
#[async_trait]impl EventHandler for Handler{
 async fn ready(&self,_:Context,r:Ready){info!("Connected as {}",r.user.name);}
 async fn message(&self,ctx:Context,msg:Message){
  if msg.author.bot{return;}
  let bot=ctx.cache.current_user().id;
  let mention=msg.mentions.iter().any(|u|u.id==bot);
  let reply=msg.referenced_message.as_ref().is_some_and(|m|m.author.id==bot);
  let l=msg.content.to_lowercase();
  let wake=l.starts_with("sena ")||l.starts_with("sena,")||l.starts_with("sen ");
  let addressed=mention||reply||wake;
  let now=SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
  let channel=msg.channel_id.get();
  enum SessionAction{Continue,Notify(&'static str),Ignore}
  let command=l.trim();
  let action={
   let mut sessions=self.sessions.lock().unwrap_or_else(|e|e.into_inner());
   sessions.retain(|_,s|s.expires_at>now);
   if addressed{
    if command=="sena stop"||command=="sen stop"{
     sessions.remove(&channel);
     SessionAction::Notify("Sesi Sena di channel ini dihentikan.")
    }else if command=="sena quiet"||command=="sena quiet on"||command=="sena quiet off"{
     let entry=sessions.entry(channel).or_insert(Session{user_id:msg.author.id.get(),expires_at:now+SESSION_TTL_SECS,quiet:false});
     entry.user_id=msg.author.id.get();
     entry.expires_at=now+SESSION_TTL_SECS;
     entry.quiet=if command.ends_with("off"){false}else{true};
     let status=if entry.quiet{"Quiet mode aktif."}else{"Quiet mode nonaktif."};
     SessionAction::Notify(status)
    }else{
     sessions.insert(channel,Session{user_id:msg.author.id.get(),expires_at:now+SESSION_TTL_SECS,quiet:false});
     SessionAction::Continue
    }
   }else if let Some(session)=sessions.get_mut(&channel){
    if session.user_id!=msg.author.id.get()||session.quiet{
     SessionAction::Ignore
    }else{
     session.expires_at=now+SESSION_TTL_SECS;
     SessionAction::Continue
    }
   }else{
    SessionAction::Ignore
   }
  };
  match action{
   SessionAction::Notify(message)=>{
    let _=msg.channel_id.say(&ctx.http,message).await;
    return;
   },
   SessionAction::Ignore=>return,
   SessionAction::Continue=>{}
  }
  let content=msg.content.split_whitespace().filter(|w|!w.starts_with("<@")).collect::<Vec<_>>().join(" ");
  let content=if content.trim().is_empty(){"Hello Sena".into()}else{content};
  let typing=msg.channel_id.start_typing(&ctx.http);
  match self.agent.respond(ctx.clone(),msg.channel_id,msg.guild_id,msg.author.id.get(),&msg.author.name,&content).await{
   Ok(answer)=>{for chunk in split_discord_message(&answer,1900){
    let message=serenity::all::CreateMessage::new().content(chunk)
      .allowed_mentions(serenity::all::CreateAllowedMentions::new());
    if let Err(e)=msg.channel_id.send_message(&ctx.http,message).await{error!("send: {e}");break;}
   }},
   Err(e)=>{error!("agent: {e}");let _=msg.channel_id.say(&ctx.http,"Maaf, aku mengalami masalah saat memproses pesan itu.").await;}
  }
  drop(typing);
 }
}

fn split_discord_message(input:&str,limit:usize)->Vec<String>{
 let mut chunks=Vec::new();let mut current=String::new();
 for word in input.split_inclusive(char::is_whitespace){
  if current.chars().count()+word.chars().count()>limit&&!current.is_empty(){chunks.push(std::mem::take(&mut current));}
  let mut rest=word;
  while rest.chars().count()>limit{
   let split_at=rest.char_indices().nth(limit).map(|(i,_)|i).unwrap_or(rest.len());
   if !current.is_empty(){chunks.push(std::mem::take(&mut current));}
   chunks.push(rest[..split_at].to_owned());rest=&rest[split_at..];
  }
  current.push_str(rest);
 }
 if !current.is_empty(){chunks.push(current);}
 if chunks.is_empty(){chunks.push(String::new());}
 chunks
}

#[cfg(test)]
mod tests{
 use super::split_discord_message;
 #[test]
 fn chunks_stay_under_discord_limit(){
  let input="🙂".repeat(4000);
  let chunks=split_discord_message(&input,1900);
  assert!(chunks.len()>1);
  assert!(chunks.iter().all(|s|s.chars().count()<=1900));
  assert_eq!(chunks.concat(),input);
 }
}
