mod agent;
mod config;
mod discord;
mod error;
mod expression;
mod llm;
mod memory;
mod math;
mod tools;

use config::Config;
use serenity::{all::GatewayIntents, Client};
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let config = Config::from_env()?;
    let memory = Arc::new(memory::MemoryStore::open(&config.memory_file)?);
    let llm = Arc::new(llm::LlmClient::new(config.clone())?);
    let registry = Arc::new(tools::ToolRegistry::new(memory.clone(), config.clone()));
    let agent = Arc::new(agent::Agent::new(
        llm,
        registry,
        memory,
        config.clone(),
    ));
    let handler = discord::Handler::new(agent, config.clone());

    let intents = GatewayIntents::GUILDS
        | GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::MESSAGE_CONTENT
        | GatewayIntents::DIRECT_MESSAGES;
    let mut client = Client::builder(&config.discord_token, intents)
        .event_handler(handler)
        .await?;

    client.start().await?;
    Ok(())
}
