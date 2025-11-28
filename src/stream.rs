use bytes::BytesMut;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::{
    api::{
        ApiVersionV4, DescribeTopicPartitionRequest, DescribeTopicPartitionResponse, FetchRequest,
        FetchResponse, ProduceRequest, ProduceResponse,
    },
    kwp_type::{KwpRead, KwpWrite},
    request::KwpRequestHeaderV2,
    response::{KwpResponse, KwpResponseHeaderV1},
};

pub async fn handle_stream(stream: &mut tokio::net::TcpStream) -> std::io::Result<()> {
    let (mut read, mut write) = stream.split();

    loop {
        let mut buf_input = [0u8; 1024];
        match read.read(&mut buf_input).await? {
            0 => {}
            n => {
                let input = &mut &buf_input[0..n];
                let message_size = i32::parse(input)?;
                println!("MESSAGE_SIZE: {message_size}");

                let header = KwpRequestHeaderV2::parse(input)?;
                // let client_id = String::from_utf8(header.client_id.to_vec()).expect("Valid utf-8");
                // println!("header client_id: {client_id}");
                let mut buf = BytesMut::new();
                match header.api_key {
                    0 => {
                        let request_body = ProduceRequest::parse(input)?;
                        let response_header = KwpResponseHeaderV1::from(header);
                        let response_body = ProduceResponse::from(request_body);
                        let response = KwpResponse {
                            header: response_header,
                            body: response_body,
                        };
                        response.write_to_buf(&mut buf);
                    }
                    1 => {
                        let request_body = FetchRequest::parse(input)?;
                        let response_header = KwpResponseHeaderV1::from(header);
                        let response_body = FetchResponse::from(request_body);
                        let response = KwpResponse {
                            header: response_header,
                            body: response_body,
                        };
                        response.write_to_buf(&mut buf);
                    }
                    18 => {
                        let response = ApiVersionV4::create_response(&header);
                        response.write_to_buf(&mut buf);
                    }
                    75 => {
                        let req_body = DescribeTopicPartitionRequest::parse(input)?;
                        let response_body = DescribeTopicPartitionResponse::from(req_body);
                        let response_header = KwpResponseHeaderV1::from(header);
                        let response = KwpResponse {
                            header: response_header,
                            body: response_body,
                        };
                        response.write_to_buf(&mut buf);
                    }
                    _ => todo!(),
                }
                write.write_all(&buf).await?;
                write.flush().await?;
            }
        }
    }
}
