use tokio::io::AsyncReadExt;

use crate::kwp::{
    kwp_type::KwpRead,
    request::{EmptyRequestBody, KwpRequest, KwpRequestHeaderV2},
};

pub async fn handle_stream(stream: &mut tokio::net::TcpStream) {
    let (mut read, mut write) = stream.split();
    let mut buf = [0u8; 1024];

    loop {
        match read.read(&mut buf).await {
            Ok(0) => {}
            Ok(n) => {
                let request: KwpRequest<KwpRequestHeaderV2, EmptyRequestBody> =
                    KwpRead::parse(&mut &buf[0..n]).expect("valid read");
                request
                    .write_response(&mut write)
                    .await
                    .expect("valid write");
            }
            Err(err) => {
                panic!("{err}")
            }
        }
    }
}
