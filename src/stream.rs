use std::{
    io::{self, Read, Write},
    net::TcpStream,
    option::IterMut,
    slice::Iter,
};

use crate::kwp::{
    api::ApiVersionV4,
    header::{KwpRequestHeaderV2, KwpResponseHeaderV0},
    parse::ParseBytes,
    KwpResponse,
};

pub fn handle_stream(stream: &mut TcpStream) {
    let request = KwpRequestHeaderV2::parse(stream).expect("valid request header");
    let response = KwpResponse {
        message_size: 0,
        header: KwpResponseHeaderV0 {
            correlation_id: request.correlation_id,
        },
        body: ApiVersionV4 { error_code: 35 },
    };
    response.write_to_stream(stream).expect("no error");
}
