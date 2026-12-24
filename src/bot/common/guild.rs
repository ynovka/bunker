use poise::serenity_prelude::{CreateCommand, GuildId, Http};

pub async fn update_guild_commands(
    http: &Http,
    commands: &[CreateCommand<'_>],
    guild_id: GuildId,
) -> bool {
    match guild_id.set_commands(http, commands).await {
        Ok(_) => true,
        Err(error) => {
            eprintln!("Failed to update commands in guild {guild_id}: {error}");
            false
        }
    }
}