use bytes::BytesMut;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::kwp::{
    api::{DescribeTopicPartitionRequest, DescribeTopicPartitionResponse},
    kwp_type::{KwpRead, KwpWrite},
    request::{EmptyRequestBody, KwpRequest, KwpRequestHeaderV2},
    response::{ApiVersionV4, KwpResponse, KwpResponseHeaderV1},
};

pub async fn handle_stream(stream: &mut tokio::net::TcpStream) -> std::io::Result<()> {
    let (mut read, mut write) = stream.split();
    let mut message_buf = [0u8; 4];

    loop {
        match read.read_exact(&mut message_buf).await? {
            0 => {}
            4 => {
                let message = i32::from_be_bytes(message_buf);
                let mut buf_input = Vec::with_capacity(message as usize);
                match read.read_exact(&mut buf_input).await? {
                    0 => {}
                    n => {
                        let input = &mut &buf_input[0..n];
                        let header = KwpRequestHeaderV2::parse(input)?;
                        let mut buf = BytesMut::new();
                        match header.api_key {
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
                    }
                }
            }
            _ => {}
        }
    }
}
