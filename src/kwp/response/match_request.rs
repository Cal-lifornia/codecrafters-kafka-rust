use crate::kwp::{
    request::KwpRequestHeaderV2,
    response::{ApiVersionV4, KwpResponseBody},
};

pub fn request_header_to_response_body(header: &KwpRequestHeaderV2) -> impl KwpResponseBody {
    match header.api_key {
        18 => match header.api_version {
            0..=4 => ApiVersionV4::new(),
            _ => ApiVersionV4::error(35),
        },
        // 75 => {}
        _ => todo!(),
    }
}
