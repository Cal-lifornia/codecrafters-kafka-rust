use crate::kwp::{parse::ParseBytes, protocol::KwpHeader};

pub struct KwpRequestHeaderV2 {
    pub message_size: i32,
    pub api_key: i16,
    pub api_version: i16,
    pub correlation_id: i32,
    pub client_id: Vec<u8>,
}

impl ParseBytes for KwpRequestHeaderV2 {
    fn parse(input: &mut impl std::io::Read) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            message_size: ParseBytes::parse(input)?,
            api_key: ParseBytes::parse(input)?,
            api_version: ParseBytes::parse(input)?,
            correlation_id: ParseBytes::parse(input)?,
            client_id: vec![],
        })
    }
}

pub struct KwpResponseHeaderV0 {
    pub correlation_id: i32,
}

impl KwpHeader for KwpResponseHeaderV0 {
    fn write_to_stream(&self, stream: &mut impl std::io::Write) -> std::io::Result<()> {
        stream.write_all(&self.correlation_id.to_be_bytes())?;
        stream.flush()?;
        Ok(())
    }
}
