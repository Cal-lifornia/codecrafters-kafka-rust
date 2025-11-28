#![allow(unused_imports)]
use std::net::TcpListener;

use codecrafters_kafka::handle_stream;

#[tokio::main]
async fn main() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:9092")
        .await
        .expect("bound port");

    loop {
        let (mut stream, _) = listener.accept().await.expect("stream");
        tokio::spawn(async move {
            if let Err(err) = handle_stream(&mut stream).await {
                eprintln!("ERR; {err}")
            }
        });
    }
}
