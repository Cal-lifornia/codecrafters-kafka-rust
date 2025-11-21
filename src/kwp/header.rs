use async_trait::async_trait;

use crate::kwp::{
    kwp_type::{KwpResponseHeader, KwpType},
    parse::{AsyncParseReader, ParseReader},
};

pub struct KwpRequestHeaderV2 {
    pub api_key: i16,
    pub api_version: i16,
    pub correlation_id: i32,
    pub client_id: Vec<u8>,
}

#[async_trait]
impl AsyncParseReader for KwpRequestHeaderV2 {
    async fn parse<W: tokio::io::AsyncRead + Unpin + Send>(input: &mut W) -> std::io::Result<Self> {
        Ok(Self {
            api_key: AsyncParseReader::parse(input).await?,
            api_version: AsyncParseReader::parse(input).await?,
            correlation_id: AsyncParseReader::parse(input).await?,
            client_id: vec![],
        })
    }
}

impl ParseReader for KwpRequestHeaderV2 {
    fn parse(input: &mut [u8]) -> std::io::Result<Self> {
        Ok(Self {
            api_key: ParseReader::parse(input)?,
            api_version: ParseReader::parse(input)?,
            correlation_id: ParseReader::parse(input)?,
            client_id: vec![],
        })
    }
}

pub struct KwpResponseHeaderV0 {
    pub correlation_id: i32,
}

impl KwpResponseHeader for KwpResponseHeaderV0 {}

impl KwpType for KwpResponseHeaderV0 {
    fn message_size(&self) -> i32 {
        self.correlation_id.message_size()
    }
    fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
        buf.put_slice(&self.correlation_id.to_be_bytes());
    }
}
