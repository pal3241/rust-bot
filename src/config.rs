use crate::error::SenaError;
#[derive(Clone,Debug)]
pub struct Config{pub discord_token:String,pub api_key:String,pub model:String,pub base_url:String,pub tenor_api_key:Option<String>,pub owner_id:Option<u64>,pub database_path:String,pub max_tool_rounds:usize}
impl Config{
 pub fn from_env()->Result<Self,SenaError>{
  let discord_token=req("DISCORD_TOKEN")?;let provider=env("LLM_PROVIDER","openrouter").to_lowercase();
  let(api_key,model,base_url)=match provider.as_str(){
   "openrouter"=>(req("OPENROUTER_API_KEY")?,env("OPENROUTER_MODEL","openai/gpt-4o-mini"),"https://openrouter.ai/api/v1".into()),
   "nvidia_nim"=>(req("NVIDIA_NIM_API_KEY")?,env("NVIDIA_NIM_MODEL","meta/llama-3.1-8b-instruct"),env("NVIDIA_NIM_BASE_URL","https://integrate.api.nvidia.com/v1")),
   x=>return Err(SenaError::Config(format!("unsupported provider {x}"))),
  };
  Ok(Self{discord_token,api_key,model,base_url,tenor_api_key:std::env::var("TENOR_API_KEY").ok(),owner_id:std::env::var("SENA_OWNER_ID").ok().and_then(|v|v.parse().ok()),database_path:env("DATABASE_PATH","data/sena.sqlite3"),max_tool_rounds:env("AGENT_MAX_TOOL_ROUNDS","5").parse::<usize>().unwrap_or(5).clamp(1,10)})
 }
}
fn env(k:&str,d:&str)->String{std::env::var(k).unwrap_or_else(|_|d.into())}
fn req(k:&str)->Result<String,SenaError>{std::env::var(k).ok().filter(|v|!v.trim().is_empty()).ok_or_else(||SenaError::Config(format!("{k} is required")))}
