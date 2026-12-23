use crate::{agent::Agent,config::Config};
use serenity::{all::{Colour,Context,CreateEmbed,CreateMessage,EventHandler,Message,Ready},async_trait};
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
   Ok(answer)=>{
    let answer=discord_plain_text(&answer);
    for chunk in split_discord_message(&answer,3900){
     let embed=CreateEmbed::new()
      .title("Sena")
      .description(chunk)
      .colour(Colour::from_rgb(88,101,242));
     let message=CreateMessage::new().embed(embed)
      .allowed_mentions(serenity::all::CreateAllowedMentions::new());
     if let Err(e)=msg.channel_id.send_message(&ctx.http,message).await{error!("send: {e}");break;}
    }
   },
   Err(e)=>{error!("agent: {e}");let _=msg.channel_id.say(&ctx.http,"Maaf, aku mengalami masalah saat memproses pesan itu.").await;}
  }
  drop(typing);
 }
}

// Discord does not render LaTeX. Convert common math notation to readable
// Unicode/plain text before placing the response inside an embed.
fn discord_plain_text(input:&str)->String{
 let mut text=input.to_owned();
 for (from,to) in [
  ("\\(",""),("\\)",""),("\\[",""),("\\]",""),
  ("\\begin{aligned}",""),("\\end{aligned}",""),
  ("\\begin{array}",""),("\\end{array}",""),
  ("\\times","×"),("\\cdot","·"),("\\div","÷"),
  ("\\pi","π"),("\\omega","ω"),("\\theta","θ"),
  ("\\alpha","α"),("\\beta","β"),("\\gamma","γ"),
  ("\\lambda","λ"),("\\infty","∞"),("\\pm","±"),
  ("\\neq","≠"),("\\leq","≤"),("\\geq","≥"),
  ("\\approx","≈"),("\\rightarrow","→"),("\\to","→"),
  ("\\in","∈"),("\\therefore","∴"),
  ("\\left",""),("\\right",""),("\\displaystyle",""),
  ("\\text",""),("\\mathrm",""),("\\mathbf",""),
  ("\\sqrt","√"),
 ]{text=text.replace(from,to);}
 text=text.replace("$$","").replace('$',"")
  .replace("\\{","{").replace("\\}","}")
  .replace('{',"(").replace('}',")");
 // Remove remaining LaTeX command escape markers, retaining the word.
 let mut plain=String::with_capacity(text.len());
 let mut chars=text.chars().peekable();
 while let Some(ch)=chars.next(){
  if ch=='\\'{
   while chars.peek().is_some_and(|c|c.is_ascii_alphabetic()){chars.next();}
  }else{plain.push(ch);}
 }
 plain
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
 use super::{discord_plain_text,split_discord_message};
 #[test]
 fn chunks_stay_under_discord_limit(){
  let input="🙂".repeat(4000);
  let chunks=split_discord_message(&input,3900);
  assert!(chunks.len()>1);
  assert!(chunks.iter().all(|s|s.chars().count()<=3900));
  assert_eq!(chunks.concat(),input);
 }
 #[test]
 fn converts_latex_delimiters_and_common_symbols(){
  let output=discord_plain_text(r"$$x^5+1=0$$ and \\(a\\) \pi \times 2");
  assert!(!output.contains('$'));
  assert!(!output.contains(r"\\("));
  assert!(output.contains("π"));
  assert!(output.contains("×"));
 }
}
