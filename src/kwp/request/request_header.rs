use async_trait::async_trait;

use crate::kwp::parse::{AsyncParseReader, ParseReader};

#[derive(Debug)]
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
    fn parse(input: &mut &[u8]) -> std::io::Result<Self> {
        Ok(Self {
            api_key: ParseReader::parse(input)?,
            api_version: ParseReader::parse(input)?,
            correlation_id: ParseReader::parse(input)?,
            client_id: vec![],
        })
    }
}
