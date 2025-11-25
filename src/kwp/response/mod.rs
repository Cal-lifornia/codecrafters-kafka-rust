mod api_version;
pub use api_version::*;
mod match_request;
pub use match_request::*;
mod response_header;
pub use response_header::*;

use crate::kwp::kwp_type::KwpWrite;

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
