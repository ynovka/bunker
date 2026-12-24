mod bot;
mod game;
mod discord_component;

#[tokio::main]
async fn main() {
    game::run().await;
    bot::run().await.expect("бот не процуе");
}
