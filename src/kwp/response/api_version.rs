use crate::{
    capabilities::CAPABILITIES,
    kwp::{kwp_type::KwpType, response::KwpResponseBody},
};

pub struct ApiVersionV4 {
    pub error_code: i16,
    pub api_keys: Vec<ApiKeyVersion>,
    pub throttle_time_ms: i32,
    pub tag_buffer: i8,
}
impl KwpResponseBody for ApiVersionV4 {}

impl KwpType for ApiVersionV4 {
    fn message_size(&self) -> i32 {
        // Size of the primitive types
        let mut out = self.error_code.message_size()
            + self.throttle_time_ms.message_size()
            + self.tag_buffer.message_size()
            + 1;

        self.api_keys
            .iter()
            .for_each(|key| out += key.message_size());
        out
    }
    fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
        let len = (self.api_keys.len() + 1) as i8;
        self.error_code.write_to_buf(buf);
        len.write_to_buf(buf);
        for api_key in &self.api_keys {
            api_key.write_to_buf(buf);
        }
        self.throttle_time_ms.write_to_buf(buf);
        self.tag_buffer.write_to_buf(buf);
    }
}

pub struct ApiKeyVersion {
    pub api_key: i16,
    pub min_version: i16,
    pub max_version: i16,
    pub tag_buffer: i8,
}

impl ApiKeyVersion {
    pub fn from_capabilities() -> Vec<Self> {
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

impl KwpType for ApiKeyVersion {
    fn message_size(&self) -> i32 {
        self.api_key.message_size()
            + self.min_version.message_size()
            + self.max_version.message_size()
            + self.tag_buffer.message_size()
    }
    fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
        self.api_key.write_to_buf(buf);
        self.min_version.write_to_buf(buf);
        self.max_version.write_to_buf(buf);
        self.tag_buffer.write_to_buf(buf);
    }
}
