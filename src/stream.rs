use std::net::TcpStream;

use crate::kwp::{header::KwpRequestHeaderV2, parse::ParseBytes, EmptyRequestBody, KwpRequest};

pub fn handle_stream(stream: &mut TcpStream) {
    let request: KwpRequest<KwpRequestHeaderV2, EmptyRequestBody> =
        KwpRequest::parse(stream).expect("no error");
    request.create_response(stream).expect("response");
}
