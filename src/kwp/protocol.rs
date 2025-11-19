use crate::kwp::{
    api::{ApiKeyVersion, ApiVersionV4},
    header::{KwpRequestHeaderV2, KwpResponseHeaderV0},
    parse::ParseBytes,
};

pub struct KwpRequest<H: ParseBytes, B: ParseBytes> {
    pub message_size: i32,
    pub header: H,
    pub body: B,
}

impl<H: ParseBytes, B: ParseBytes> ParseBytes for KwpRequest<H, B> {
    fn parse(input: &mut impl std::io::Read) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            message_size: ParseBytes::parse(input)?,
            header: H::parse(input)?,
            body: B::parse(input)?,
        })
    }
}

pub struct EmptyRequestBody;

impl ParseBytes for EmptyRequestBody {
    fn parse(_input: &mut impl std::io::Read) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self)
    }
}

impl<B: ParseBytes> KwpRequest<KwpRequestHeaderV2, B> {
    pub fn create_response(&self, stream: &mut impl std::io::Write) -> std::io::Result<()> {
        match self.header.api_key {
            18 => {
                let header = KwpResponseHeaderV0 {
                    correlation_id: self.header.correlation_id,
                };
                let res = match self.header.api_version {
                    0..=4 => KwpResponse {
                        header,
                        body: ApiVersionV4 {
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
                    },
                    _ => KwpResponse {
                        header,
                        body: ApiVersionV4 {
                            error_code: 35,
                            api_keys: vec![],
                            throttle_time_ms: 0,
                            tag_buffer: 0,
                        },
                    },
                };
                res.write_to_stream(stream)
            }
            _ => todo!(),
        }
    }
}

pub struct KwpResponse<H: KwpResponseHeader, B: KwpResponseBody> {
    pub header: H,
    pub body: B,
}

impl<H: KwpResponseHeader, B: KwpResponseBody> KwpType for KwpResponse<H, B> {
    fn message_size(&self) -> i32 {
        self.header.message_size() + self.body.message_size()
    }
    fn write_to_stream(&self, stream: &mut impl std::io::Write) -> std::io::Result<()> {
        stream.write_all(&self.message_size().to_be_bytes())?;
        self.header.write_to_stream(stream)?;
        self.body.write_to_stream(stream)?;
        stream.flush()?;
        Ok(())
    }
}

pub trait KwpType: Sized {
    // Get the size of the type on each field including fields which when empty takes up one byte ie i8
    fn message_size(&self) -> i32;
    fn write_to_stream(&self, stream: &mut impl std::io::Write) -> std::io::Result<()>;
}

pub trait KwpResponseBody: KwpType {}

pub trait KwpResponseHeader: KwpType {}
