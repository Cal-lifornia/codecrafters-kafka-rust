use crate::kwp::{kwp_type::KwpWrite, request::KwpRequestHeaderV2};

pub trait KwpResponseBody: KwpWrite + Sized {}

pub trait KwpResponseHeader: KwpWrite + Sized {}
pub struct KwpResponse<H: KwpResponseHeader, B: KwpResponseBody> {
    pub header: H,
    pub body: B,
}

impl<H: KwpResponseHeader, B: KwpResponseBody> KwpWrite for KwpResponse<H, B> {
    fn message_size(&self) -> i32 {
        self.header.message_size() + self.body.message_size()
    }
    fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
        self.message_size().write_to_buf(buf);
        self.header.write_to_buf(buf);
        self.body.write_to_buf(buf);
    }
}

pub struct KwpResponseHeaderV0 {
    pub correlation_id: i32,
}

impl From<KwpRequestHeaderV2> for KwpResponseHeaderV0 {
    fn from(value: KwpRequestHeaderV2) -> Self {
        Self {
            correlation_id: value.correlation_id,
        }
    }
}

impl KwpResponseHeader for KwpResponseHeaderV0 {}

impl KwpWrite for KwpResponseHeaderV0 {
    fn message_size(&self) -> i32 {
        self.correlation_id.message_size()
    }
    fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
        buf.put_slice(&self.correlation_id.to_be_bytes());
    }
}

pub struct KwpResponseHeaderV1 {
    pub correlation_id: i32,
    pub tag_buffer: i8,
}

impl From<KwpRequestHeaderV2> for KwpResponseHeaderV1 {
    fn from(value: KwpRequestHeaderV2) -> Self {
        Self {
            correlation_id: value.correlation_id,
            tag_buffer: 0,
        }
    }
}

impl KwpResponseHeader for KwpResponseHeaderV1 {}

impl KwpWrite for KwpResponseHeaderV1 {
    fn message_size(&self) -> i32 {
        self.correlation_id.message_size() + self.tag_buffer.message_size()
    }
    fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
        self.correlation_id.write_to_buf(buf);
        self.tag_buffer.write_to_buf(buf);
    }
}
