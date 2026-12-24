mod handlers;
mod commands;
mod common;

use commands::*;
use std::{
    time::Instant,
    sync::{Arc, atomic::AtomicBool}
};
use poise::serenity_prelude::{
    EventHandler,
    self as serenity,
};


type Data = ();
pub(crate) type Error = Box<dyn std::error::Error + Send + Sync>;
type Context<'a> = poise::Context<'a, Data, Error>;


pub(crate) async fn run() -> Result<(), Error> {
    let started_at = Instant::now();

    dotenvy::dotenv().ok();

    let token = serenity::Token::from_env("DISCORD_TOKEN")?;
    let intents = serenity::GatewayIntents::non_privileged();

    let options = poise::FrameworkOptions {
        commands: vec![
            ping::ping()
        ],
        ..Default::default()
    };

    let application_commands = poise::builtins::create_application_commands(&options.commands);

    let event_handler: Arc<dyn EventHandler> = Arc::new(handlers::Handler {
        started_at,
        commands: application_commands.into(),
        guild_sync_started: AtomicBool::new(false),
    });

    let mut client = serenity::ClientBuilder::new(token, intents)
        .event_handler(event_handler)
        .framework(Box::new(poise::Framework::new(options)))
        .await?;

    client.start().await?;
    Ok(())
}
