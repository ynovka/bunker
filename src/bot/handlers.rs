mod guild_create;

use super::common::guild::update_guild_commands;
use std::{
    time::Instant,
    sync::{
        Arc, 
        atomic::{AtomicBool, Ordering},
    }
};
use poise::serenity_prelude::{
    FullEvent,
    EventHandler,
    self as serenity
};

pub struct Handler {
    pub started_at: Instant,
    pub commands: Arc<[serenity::CreateCommand<'static>]>,
    pub guild_sync_started: AtomicBool,
}

#[serenity::async_trait]
impl EventHandler for Handler {
    async fn dispatch(&self, ctx: &serenity::Context, event: &FullEvent) {
        match event {
            FullEvent::GuildCreate {
                guild,
                is_new: Some(true),
                ..
            } => guild_create::handle(&ctx.http, &self.commands, guild.id()).await,
            _ => {}
        }

        if let FullEvent::Ready { data_about_bot, .. } = event {
            if self.guild_sync_started.swap(true, Ordering::Relaxed) {
                return;
            }

            println!(
                "Bot started in {} ms",
                self.started_at.elapsed().as_millis()
            );

            let http = Arc::clone(&ctx.http);
            let commands = Arc::clone(&self.commands);
            let guild_ids: Vec<_> = data_about_bot.guilds.iter().map(|guild| guild.id).collect();

            tokio::spawn(async move {
                let sync_started_at = Instant::now();
                let guild_count = guild_ids.len();
                let mut updated_count = 0;

                for guild_id in guild_ids {
                    if update_guild_commands(&http, &commands, guild_id).await {
                        updated_count += 1;
                    }
                }

                println!(
                    "Bot updated {}/{} guilds in {} ms",
                    updated_count,
                    guild_count,
                    sync_started_at.elapsed().as_millis()
                );
            });
        }
    }
}
