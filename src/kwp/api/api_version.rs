use crate::kwp::protocol::KwpBody;

pub struct ApiVersionV4 {
    pub error_code: i16,
}

impl KwpBody for ApiVersionV4 {
    fn write_to_stream(&self, stream: &mut impl std::io::Write) -> std::io::Result<()> {
        stream.write_all(&self.error_code.to_be_bytes())?;
        stream.flush()?;
        Ok(())
    }
}
