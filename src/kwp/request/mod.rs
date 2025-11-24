use async_trait::async_trait;
use tokio::io::{AsyncWrite, AsyncWriteExt};

use crate::kwp::{
    kwp_type::KwpType,
    parse::{AsyncParseReader, ParseReader},
    response::{request_header_to_response_body, KwpResponse, KwpResponseHeaderV0},
};

mod request_header;
pub use request_header::*;

#[derive(Debug)]
pub struct KwpRequest<H, B> {
    pub message_size: i32,
    pub header: H,
    pub body: B,
}

#[async_trait]
impl<H: AsyncParseReader + Send, B: AsyncParseReader + Send> AsyncParseReader for KwpRequest<H, B> {
    async fn parse<W: tokio::io::AsyncRead + Unpin + Send>(input: &mut W) -> std::io::Result<Self> {
        Ok(Self {
            message_size: AsyncParseReader::parse(input).await?,
            header: H::parse(input).await?,
            body: B::parse(input).await?,
        })
    }
}

impl<H: ParseReader, B: ParseReader> ParseReader for KwpRequest<H, B> {
    fn parse(input: &mut &[u8]) -> std::io::Result<Self> {
        Ok(Self {
            message_size: ParseReader::parse(input)?,
            header: H::parse(input)?,
            body: B::parse(input)?,
        })
    }
}

#[derive(Debug)]
pub struct EmptyRequestBody;

#[async_trait]
impl AsyncParseReader for EmptyRequestBody {
    async fn parse<W: tokio::io::AsyncRead + Unpin + Send>(
        _input: &mut W,
    ) -> std::io::Result<Self> {
        Ok(Self)
    }
}

impl ParseReader for EmptyRequestBody {
    fn parse(_input: &mut &[u8]) -> std::io::Result<Self> {
        Ok(Self)
    }
}

impl<B> KwpRequest<KwpRequestHeaderV2, B> {
    pub async fn write_response<W: AsyncWrite + Unpin>(
        &self,
        writer: &mut W,
    ) -> std::io::Result<()> {
        let mut buf = bytes::BytesMut::new();
        let body = request_header_to_response_body(&self.header);

        let response_header = KwpResponseHeaderV0 {
            correlation_id: self.header.correlation_id,
        };
        let response = KwpResponse {
            header: response_header,
            body,
        };
        response.write_to_buf(&mut buf);
        writer.write_all(&buf).await?;
        Ok(())
    }
}
