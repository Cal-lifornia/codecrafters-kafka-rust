use kafka_macro::KwpRead;

use crate::kwp::kwp_type::{KwpRead, NullableString};

#[derive(Debug)]
pub struct KwpRequest<H, B> {
    pub message_size: i32,
    pub header: H,
    pub body: B,
}

pub trait RequestBody {}
pub trait RequestHeader {}

impl<H: KwpRead, B: KwpRead> KwpRead for KwpRequest<H, B> {
    fn parse(input: &mut &[u8]) -> std::io::Result<Self> {
        Ok(Self {
            message_size: KwpRead::parse(input)?,
            header: H::parse(input)?,
            body: B::parse(input)?,
        })
    }
}

#[derive(Debug)]
pub struct EmptyRequestBody;

impl KwpRead for EmptyRequestBody {
    fn parse(_input: &mut &[u8]) -> std::io::Result<Self> {
        Ok(Self)
    }
}

// impl<B> KwpRequest<KwpRequestHeaderV2, B> {
//     pub async fn write_response<W: AsyncWrite + Unpin>(
//         &self,
//         writer: &mut W,
//     ) -> std::io::Result<()> {
//         let mut buf = bytes::BytesMut::new();
//         let body = request_header_to_response_body(&self.header);

//         let response_header = KwpResponseHeaderV0 {
//             correlation_id: self.header.correlation_id,
//         };
//         let response = KwpResponse {
//             header: response_header,
//             body,
//         };
//         response.write_to_buf(&mut buf);
//         writer.write_all(&buf).await?;
//         Ok(())
//     }
// }
#[derive(Debug, KwpRead)]
pub struct KwpRequestHeaderV2 {
    pub api_key: i16,
    pub api_version: i16,
    pub correlation_id: i32,
    pub client_id: NullableString,
    pub tag_buffer: u8,
}
