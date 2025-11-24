use crate::kwp::{kwp_type::KwpWrite, response::KwpResponseHeader};

pub struct KwpResponseHeaderV0 {
    pub correlation_id: i32,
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
