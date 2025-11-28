use std::ops::Deref;

use integer_encoding::{VarInt, VarIntReader};

use crate::kwp_type::{KwpRead, KwpWrite};

#[derive(Debug, Clone)]
pub struct KwpArray<T>(Vec<T>);

impl<T> From<Vec<T>> for KwpArray<T> {
    fn from(value: Vec<T>) -> Self {
        Self(value)
    }
}

impl<T> Deref for KwpArray<T> {
    type Target = [T];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T: KwpRead> KwpRead for KwpArray<T> {
    fn parse(input: &mut &[u8]) -> std::io::Result<Self> {
        let len = i32::parse(input)?;
        if len.is_negative() {
            Ok(KwpArray(vec![]))
        } else {
            let mut out: Vec<T> = vec![];
            for _ in 0..len {
                out.push(T::parse(input)?);
            }
            Ok(KwpArray(out))
        }
    }
}

impl<T: KwpWrite> KwpWrite for KwpArray<T> {
    fn message_size(&self) -> i32 {
        let mut size = 1;
        self.0.iter().for_each(|item| size += item.message_size());
        size
    }
    fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
        let len = self.0.len() as i32;
        if len == 0 {
            i32::write_to_buf(&-1, buf);
        } else {
            len.write_to_buf(buf);
            self.0.iter().for_each(|item| item.write_to_buf(buf));
        }
    }
}

#[derive(Clone, Debug)]
pub struct CompactArray<T>(Vec<T>);

impl<T> Deref for CompactArray<T> {
    type Target = [T];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> From<Vec<T>> for CompactArray<T> {
    fn from(value: Vec<T>) -> Self {
        Self(value)
    }
}

impl<T: KwpRead> KwpRead for CompactArray<T> {
    fn parse(input: &mut &[u8]) -> std::io::Result<Self> {
        let len: usize = input.read_varint()?;
        let len = len.saturating_sub(1);
        if len == 0 {
            Ok(Self(vec![]))
        } else {
            let mut out: Vec<T> = vec![];
            for _ in 0..len {
                out.push(T::parse(input)?);
            }
            Ok(CompactArray(out))
        }
    }
}

impl<T: KwpWrite> KwpWrite for CompactArray<T> {
    fn message_size(&self) -> i32 {
        let mut size = (self.0.len() + 1).required_space() as i32;
        self.0.iter().for_each(|item| size += item.message_size());
        size
    }
    fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
        let len = (self.0.len() + 1).encode_var_vec();
        buf.put_slice(&len);
        self.0.iter().for_each(|item| item.write_to_buf(buf));
    }
}

// pub struct RecordArray<T>(Vec<T>);

// impl<T: KwpRead> KwpRead for RecordArray<T> {
//     fn parse(input: &mut &[u8]) -> std::io::Result<Self> {
//         let len: i64 = input.read_varint()?;
//         let mut out: Vec<T> = vec![];
//         for _ in 0..(len - 1) {
//             out.push(T::parse(input)?);
//         }
//         Ok(Self(out))
//     }
// }

// impl<T: KwpWrite> KwpWrite for RecordArray<T> {
//     fn message_size(&self) -> i32 {
//         let mut size = self.0.len().required_space() as i32;
//         self.0.iter().for_each(|item| size += item.message_size());
//         size
//     }
//     fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
//         let len = (self.0.len() as i32).encode_var_vec();
//         buf.put_slice(&len);
//         self.0.iter().for_each(|item| item.write_to_buf(buf));
//     }
// }
