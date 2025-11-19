use crate::kwp::parse::ParseBytes;

pub struct KwpRequest<H: ParseBytes, B: ParseBytes> {
    pub message_size: i32,
    pub header: H,
    pub body: B,
}

pub struct KwpResponse<H: KwpHeader, B: KwpBody> {
    pub message_size: i32,
    pub header: H,
    pub body: B,
}

impl<H: KwpHeader, B: KwpBody> KwpResponse<H, B> {
    pub fn write_to_stream(&self, stream: &mut impl std::io::Write) -> std::io::Result<()> {
        stream.write_all(&self.message_size.to_be_bytes())?;
        self.header.write_to_stream(stream)?;
        self.body.write_to_stream(stream)?;
        Ok(())
    }
}

pub trait KwpBody {
    fn write_to_stream(&self, stream: &mut impl std::io::Write) -> std::io::Result<()>;
}

pub trait KwpHeader {
    fn write_to_stream(&self, stream: &mut impl std::io::Write) -> std::io::Result<()>;
}
