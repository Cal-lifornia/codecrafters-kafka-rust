use bytes::{Buf, BytesMut};
use tokio::io::AsyncReadExt;

use crate::kwp::{
    header::KwpRequestHeaderV2,
    parse::{AsyncParseReader, ParseReader},
    EmptyRequestBody, KwpRequest,
};

pub async fn handle_stream(stream: &mut tokio::net::TcpStream) {
    let (mut read, mut write) = stream.split();
    let mut buf = [0u8; 1024];

    loop {
        match read.read(&mut buf).await {
            Ok(0) => {}
            Ok(n) => {
                let request: KwpRequest<KwpRequestHeaderV2, EmptyRequestBody> =
                    ParseReader::parse(&mut buf[0..n]).expect("valid read");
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
