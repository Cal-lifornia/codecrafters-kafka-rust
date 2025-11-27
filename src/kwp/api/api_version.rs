use kafka_macro::KwpWrite;

use crate::{
    capabilities::CAPABILITIES,
    kwp::{
        request::KwpRequestHeaderV2,
        response::{KwpResponse, KwpResponseBody, KwpResponseHeaderV0},
    },
};

#[derive(KwpWrite)]
pub struct ApiVersionV4 {
    error_code: i16,
    api_keys: Vec<ApiKeyVersion>,
    throttle_time_ms: i32,
    tag_buffer: i8,
}

impl ApiVersionV4 {
    pub fn new() -> Self {
        Self {
            error_code: 0,
            api_keys: ApiKeyVersion::from_capabilities(),
            throttle_time_ms: 0,
            tag_buffer: 0,
        }
    }
    pub fn error(error_code: i16) -> Self {
        Self {
            error_code,
            api_keys: vec![],
            throttle_time_ms: 0,
            tag_buffer: 0,
        }
    }
    pub fn create_response(header: &KwpRequestHeaderV2) -> KwpResponse<KwpResponseHeaderV0, Self> {
        let response_header = KwpResponseHeaderV0 {
            correlation_id: header.correlation_id,
        };
        match header.api_version {
            0..=4 => KwpResponse {
                header: response_header,
                body: Self::new(),
            },
            _ => KwpResponse {
                header: response_header,
                body: Self::error(35),
            },
        }
    }
}

impl Default for ApiVersionV4 {
    fn default() -> Self {
        Self::new()
    }
}

impl KwpResponseBody for ApiVersionV4 {}

// impl KwpWrite for ApiVersionV4 {
//     fn message_size(&self) -> i32 {
//         self.error_code.message_size()
//             + self.api_keys.message_size()
//             + self.throttle_time_ms.message_size()
//             + self.tag_buffer.message_size()
//     }
//     fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
//         self.error_code.write_to_buf(buf);
//         self.api_keys.write_to_buf(buf);
//         self.throttle_time_ms.write_to_buf(buf);
//         self.tag_buffer.write_to_buf(buf);
//     }
// }

#[derive(KwpWrite)]
pub struct ApiKeyVersion {
    pub api_key: i16,
    pub min_version: i16,
    pub max_version: i16,
    pub tag_buffer: i8,
}

impl ApiKeyVersion {
    fn from_capabilities() -> Vec<Self> {
        let mut apis = vec![];
        CAPABILITIES.iter().for_each(|capability| {
            apis.push(Self {
                api_key: capability.key_num,
                min_version: capability.min_version,
                max_version: capability.max_version,
                tag_buffer: 0,
            });
        });
        apis
    }
}

// impl KwpWrite for ApiKeyVersion {
//     fn message_size(&self) -> i32 {
//         self.api_key.message_size()
//             + self.min_version.message_size()
//             + self.max_version.message_size()
//             + self.tag_buffer.message_size()
//     }
//     fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
//         self.api_key.write_to_buf(buf);
//         self.min_version.write_to_buf(buf);
//         self.max_version.write_to_buf(buf);
//         self.tag_buffer.write_to_buf(buf);
//     }
// }
