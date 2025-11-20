#![allow(unused_imports)]
use std::net::TcpListener;

use codecrafters_kafka::handle_stream;

#[tokio::main]
async fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    println!("Logs from your program will appear here!");

    // TODO: Uncomment the code below to pass the first stage

    let listener = tokio::net::TcpListener::bind("127.0.0.1:9992").await?;

    loop {
        match listener.accept().await {
            Ok((stream, _)) => handle_stream(stream),
            Err(err) => eprintln!("ERR: {err}"),
        }
    }
}
