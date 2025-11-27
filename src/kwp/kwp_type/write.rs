pub trait KwpWrite: Sized {
    // Get the size of the type on each field including fields which when empty takes up one byte ie i8
    fn message_size(&self) -> i32;
    fn write_to_buf(&self, buf: &mut impl bytes::BufMut);
}

impl KwpWrite for bool {
    fn message_size(&self) -> i32 {
        1
    }
    fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
        if *self {
            buf.put_u8(1);
        } else {
            buf.put_u8(0);
        }
    }
}

impl<T: KwpWrite> KwpWrite for Vec<T> {
    fn message_size(&self) -> i32 {
        let mut size = 1;
        self.iter().for_each(|item| size += item.message_size());
        size
    }
    fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
        let len = self.len() as u8 + 1;
        len.write_to_buf(buf);
        self.iter().for_each(|item| item.write_to_buf(buf));
    }
}

macro_rules! kwp_write_num {
    ($num_str:expr, $num:ty) => {
        impl KwpWrite for $num {
            fn message_size(&self) -> i32 {
                size_of::<$num>() as i32
            }

            fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
                buf.put_slice(&self.to_be_bytes());
            }
        }
    };
}

kwp_write_num!("u8", u8);
kwp_write_num!("i8", i8);
kwp_write_num!("i16", i16);
kwp_write_num!("i32", i32);
kwp_write_num!("i64", i64);
