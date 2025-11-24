use crate::kwp::{
    request::KwpRequestHeaderV2,
    response::{ApiKeyVersion, ApiVersionV4, KwpResponseBody},
};

pub fn request_header_to_response_body(header: &KwpRequestHeaderV2) -> impl KwpResponseBody {
    match header.api_key {
        18 => match header.api_version {
            0..=4 => ApiVersionV4 {
                error_code: 0,
                api_keys: vec![ApiKeyVersion {
                    api_key: 18,
                    min_version: 0,
                    max_version: 4,
                    tag_buffer: 0,
                }],
                throttle_time_ms: 0,
                tag_buffer: 0,
            },
            _ => ApiVersionV4 {
                error_code: 35,
                api_keys: vec![],
                throttle_time_ms: 0,
                tag_buffer: 0,
            },
        },
        _ => todo!(),
    }
}
