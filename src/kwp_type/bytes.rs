use std::ops::Deref;

use integer_encoding::VarInt;

use crate::kwp_type::{KwpRead, KwpVarUInt, KwpWrite};

#[derive(Debug, Clone)]
pub struct CompactBytes(bytes::Bytes);

impl Deref for CompactBytes {
    type Target = bytes::Bytes;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<bytes::Bytes> for CompactBytes {
    fn from(value: bytes::Bytes) -> Self {
        Self(value)
    }
}

impl KwpRead for CompactBytes {
    fn parse(input: &mut &[u8]) -> std::io::Result<Self> {
        let len = (KwpVarUInt::parse(input)?.deref()) - 1;
        let (split, rest) = input.split_at(len);
        *input = rest;
        Ok(Self(bytes::Bytes::copy_from_slice(split)))
    }
}

impl KwpWrite for CompactBytes {
    fn message_size(&self) -> i32 {
        (self.len().required_space() + self.len()) as i32
    }
    fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
        let len = (self.len() + 1).encode_var_vec();
        buf.put_slice(&len);
        buf.put_slice(self);
    }
}

#[derive(Debug, Clone)]
pub struct CompactNullableBytes(bytes::Bytes);

impl From<bytes::Bytes> for CompactNullableBytes {
    fn from(value: bytes::Bytes) -> Self {
        Self(value)
    }
}

impl Deref for CompactNullableBytes {
    type Target = bytes::Bytes;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl KwpRead for CompactNullableBytes {
    fn parse(input: &mut &[u8]) -> std::io::Result<Self> {
        let len = (KwpVarUInt::parse(input)?.deref()) - 1;
        if len == 0 {
            Ok(Self(bytes::Bytes::new()))
        } else {
            let (split, rest) = input.split_at(len);
            *input = rest;
            Ok(Self(bytes::Bytes::copy_from_slice(split)))
        }
    }
}

impl KwpWrite for CompactNullableBytes {
    fn message_size(&self) -> i32 {
        ((self.len() + 1).required_space() + self.len()) as i32
    }
    fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
        let len = (self.len() + 1).encode_var_vec();
        buf.put_slice(&len);
        if !self.is_empty() {
            buf.put_slice(self);
        }
    }
}
