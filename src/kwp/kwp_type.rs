pub trait KwpType: Sized {
    // Get the size of the type on each field including fields which when empty takes up one byte ie i8
    fn message_size(&self) -> i32;
    fn write_to_buf(&self, buf: &mut impl bytes::BufMut);
}

pub trait KwpResponseBody: KwpType {}

pub trait KwpResponseHeader: KwpType {}

impl KwpType for i8 {
    fn message_size(&self) -> i32 {
        1
    }
    fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
        buf.put_slice(&self.to_be_bytes());
    }
}

impl KwpType for i16 {
    fn message_size(&self) -> i32 {
        2
    }
    fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
        buf.put_slice(&self.to_be_bytes());
    }
}

impl KwpType for i32 {
    fn message_size(&self) -> i32 {
        4
    }
    fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
        buf.put_slice(&self.to_be_bytes());
    }
}
