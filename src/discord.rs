use crate::{agent::Agent,config::Config};use serenity::{all::{Context,EventHandler,Message,Ready},async_trait};use std::sync::Arc;use tracing::{error,info};
pub struct Handler{agent:Arc<Agent>,_cfg:Config}impl Handler{pub fn new(agent:Arc<Agent>,cfg:Config)->Self{Self{agent,_cfg:cfg}}}
#[async_trait]impl EventHandler for Handler{
 async fn ready(&self,_:Context,r:Ready){info!("Connected as {}",r.user.name);}
 async fn message(&self,ctx:Context,msg:Message){
  if msg.author.bot{return;}
  let bot=ctx.cache.current_user().id;
  let mention=msg.mentions.iter().any(|u|u.id==bot);
  let reply=msg.referenced_message.as_ref().is_some_and(|m|m.author.id==bot);
  let l=msg.content.to_lowercase();
  let wake=l.starts_with("sena ")||l.starts_with("sena,")||l.starts_with("sen ");
  if !(mention||reply||wake){return;}
  let content=msg.content.split_whitespace().filter(|w|!w.starts_with("<@")).collect::<Vec<_>>().join(" ");
  let content=if content.trim().is_empty(){"Hello Sena".into()}else{content};

  // Keep Discord's typing indicator active while the LLM and tools are running.
  let typing=msg.channel_id.start_typing(&ctx.http);
  match self.agent.respond(ctx.clone(),msg.channel_id,msg.guild_id,msg.author.id.get(),&msg.author.name,&content).await{
   Ok(a)=>if let Err(e)=msg.channel_id.say(&ctx.http,a).await{error!("send: {e}")},
   Err(e)=>{error!("agent: {e}");let _=msg.channel_id.say(&ctx.http,"Maaf, aku mengalami masalah saat memproses pesan itu.").await;}
  }
  drop(typing);
 }
}
