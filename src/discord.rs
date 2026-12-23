use crate::{agent::Agent,config::Config};
use serenity::{all::{Context,EventHandler,Message,Ready},async_trait};
use std::sync::Arc;
use tracing::{error,info};

pub struct Handler{agent:Arc<Agent>,_cfg:Config}
impl Handler{
 pub fn new(agent:Arc<Agent>,cfg:Config)->Self{Self{agent,_cfg:cfg}}
}
#[async_trait]impl EventHandler for Handler{
 async fn ready(&self,_:Context,r:Ready){info!("Connected as {}",r.user.name);}
 async fn message(&self,ctx:Context,msg:Message){
  if msg.author.bot{return;}
  let bot=ctx.cache.current_user().id;
  let mention=msg.mentions.iter().any(|u|u.id==bot);
  let reply=msg.referenced_message.as_ref().is_some_and(|m|m.author.id==bot);
  // Sena only responds to direct mentions or replies to Sena.
  if !mention&&!reply{return;}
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
