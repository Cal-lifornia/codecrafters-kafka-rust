use tokio::io::BufWriter;

use crate::kwp::{
    api::{ApiKeyVersion, ApiVersionV4},
    header::{KwpRequestHeaderV2, KwpResponseHeaderV0},
    kwp_type::{KwpResponseBody, KwpResponseHeader, KwpType},
    parse::ParseReader,
};

pub struct KwpRequest<H: ParseReader, B: ParseReader> {
    pub message_size: i32,
    pub header: H,
    pub body: B,
}

impl<H: ParseReader, B: ParseReader> ParseReader for KwpRequest<H, B> {
    fn parse(input: &mut impl std::io::Read) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            message_size: ParseReader::parse(input)?,
            header: H::parse(input)?,
            body: B::parse(input)?,
        })
    }
}

pub struct EmptyRequestBody;

impl ParseReader for EmptyRequestBody {
    fn parse(_input: &mut impl std::io::Read) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self)
    }
}

impl<B: ParseReader> KwpRequest<KwpRequestHeaderV2, B> {
    pub async fn write_response(&self, writer: &mut BufWriter<impl s>) -> std::io::Result<()> {
        let mut buf = bytes::BytesMut::new();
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
                res.write_to_buf(&mut buf);
                writer.write_all(&buf)?;
                Ok(())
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
    fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
        self.message_size().write_to_buf(buf);
        self.header.write_to_buf(buf);
        self.body.write_to_buf(buf);
    }
}
