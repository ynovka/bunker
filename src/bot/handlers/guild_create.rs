use crate::bot::common::guild::update_guild_commands;
use poise::serenity_prelude::{CreateCommand, GuildId, Http};

pub(super) async fn handle(http: &Http, commands: &[CreateCommand<'_>], guild_id: GuildId) {
    if update_guild_commands(http, commands, guild_id).await {
        println!("RBot registered commands in new guild {guild_id}");
    }
}
