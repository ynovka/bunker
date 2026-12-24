mod bot;
mod game;

#[tokio::main]
async fn main() {
    game::run().await;
    bot::run().await.expect("бот не процуе");
}
