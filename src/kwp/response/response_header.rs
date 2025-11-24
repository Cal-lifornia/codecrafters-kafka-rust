use crate::kwp::{kwp_type::KwpType, response::KwpResponseHeader};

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
