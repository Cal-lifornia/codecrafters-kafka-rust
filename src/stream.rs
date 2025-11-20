use std::net::TcpStream;

use crate::kwp::{header::KwpRequestHeaderV2, parse::ParseReader, EmptyRequestBody, KwpRequest};

pub async fn handle_stream(stream: &mut tokio::net::TcpStream) {
    let request: KwpRequest<KwpRequestHeaderV2, EmptyRequestBody> =
        KwpRequest::parse(stream).expect("no error");
    request.write_response(stream).expect("response");
}
