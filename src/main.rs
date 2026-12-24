mod bot;
mod game;
mod discord_components;

#[tokio::main]
async fn main() {
    game::run().await;
    bot::run().await.expect("бот не процуе");
}
