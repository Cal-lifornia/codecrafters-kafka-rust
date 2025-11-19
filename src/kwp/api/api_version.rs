use crate::kwp::kwp_type::{KwpResponseBody, KwpType};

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
    fn write_to_stream(&self, stream: &mut impl std::io::Write) -> std::io::Result<()> {
        let len = (self.api_keys.len() + 1) as i8;
        stream.write_all(&self.error_code.to_be_bytes())?;
        stream.write_all(&len.to_be_bytes())?;
        for api_key in &self.api_keys {
            api_key.write_to_stream(stream)?;
        }
        stream.write_all(&self.throttle_time_ms.to_be_bytes())?;
        stream.write_all(&self.tag_buffer.to_be_bytes())?;
        stream.flush()?;
        Ok(())
    }
}

pub struct ApiKeyVersion {
    pub api_key: i16,
    pub min_version: i16,
    pub max_version: i16,
    pub tag_buffer: i8,
}

impl KwpType for ApiKeyVersion {
    fn message_size(&self) -> i32 {
        self.api_key.message_size()
            + self.min_version.message_size()
            + self.max_version.message_size()
            + self.tag_buffer.message_size()
    }
    fn write_to_stream(&self, stream: &mut impl std::io::Write) -> std::io::Result<()> {
        stream.write_all(&self.api_key.to_be_bytes())?;
        stream.write_all(&self.min_version.to_be_bytes())?;
        stream.write_all(&self.max_version.to_be_bytes())?;
        stream.write_all(&self.tag_buffer.to_be_bytes())?;
        stream.flush()?;
        Ok(())
    }
}
