mod bot;
mod game;
mod discord_component;

// use std::fs;
// use logos::Logos;

#[tokio::main]
async fn main() {

    // if let Ok(source) = fs::read_to_string("components/example.dc") {
    //     let mut lex = discord_component::lexer::Token::lexer(&*source);
    //
    //     while lex.next() != None {
    //         println!("{}", lex.slice())
    //     }
    // }

    game::run().await;
    bot::run().await.expect("бот не процуе");
}
