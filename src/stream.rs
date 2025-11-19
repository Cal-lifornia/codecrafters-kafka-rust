use std::net::TcpStream;

use crate::kwp::{
    api::{ApiKeyVersion, ApiVersionV4},
    header::{KwpRequestHeaderV2, KwpResponseHeaderV0},
    parse::ParseBytes,
    EmptyRequestBody, KwpRequest, KwpResponse, KwpType,
};

pub fn handle_stream(stream: &mut TcpStream) {
    let request: KwpRequest<KwpRequestHeaderV2, EmptyRequestBody> =
        KwpRequest::parse(stream).expect("no error");
    request.create_response(stream).expect("response");
}
