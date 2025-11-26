use std::io::Read;

use bytes::{Bytes, BytesMut};
use integer_encoding::{VarInt, VarIntReader};

use crate::kwp::kwp_type::{KwpRead, KwpWrite};

#[derive(Debug, Clone)]
pub struct CompactString(Bytes);

impl From<Bytes> for CompactString {
    fn from(value: Bytes) -> Self {
        Self(value)
    }
}

impl std::ops::Deref for KwpString {
    type Target = Bytes;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl KwpRead for KwpString {
    fn parse(input: &mut &[u8]) -> std::io::Result<Self> {
        let len = i16::parse(input)?;
        if len.is_negative() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "length must not be zero",
            ));
        }
        let (split, rest) = input.split_at(len as usize);
        *input = rest;
        Ok(Self(Bytes::copy_from_slice(split)))
    }
}

impl KwpWrite for KwpString {
    fn message_size(&self) -> i32 {
        (size_of::<i16>() + self.len()) as i32
    }
    fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
        let len = self.len() as i16;
        len.write_to_buf(buf);
        buf.put_slice(self);
    }
}

impl std::ops::Deref for CompactString {
    type Target = Bytes;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone)]
pub struct KwpString(Bytes);

impl KwpRead for CompactString {
    fn parse(input: &mut &[u8]) -> std::io::Result<Self> {
        let len: usize = input.read_varint()?;
        let (split, rest) = input.split_at(len - 1);
        *input = rest;
        Ok(Self(Bytes::copy_from_slice(split)))
    }
}

impl KwpWrite for CompactString {
    fn message_size(&self) -> i32 {
        (self.len() + self.len().required_space()) as i32
    }
    fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
        let len = (self.len()).saturating_add(1).encode_var_vec();
        buf.put_slice(&len);
        buf.put_slice(self);
    }
}

#[derive(Debug, Clone)]
pub struct NullableString(Bytes);

impl std::ops::Deref for NullableString {
    type Target = Bytes;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl KwpRead for NullableString {
    fn parse(input: &mut &[u8]) -> std::io::Result<Self> {
        let len = i16::parse(input)?;
        if len == -1 {
            return Ok(Self(Bytes::new()));
        }
        let (split, rest) = input.split_at(len as usize);
        *input = rest;
        Ok(Self(Bytes::copy_from_slice(split)))
    }
}

impl KwpWrite for NullableString {
    fn message_size(&self) -> i32 {
        let mut out = size_of::<i16>() as i32;
        if !self.is_empty() {
            out += self.len() as i32
        }
        out
    }

    fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
        if self.is_empty() {
            buf.put_i16(-1);
        } else {
            let len = self.len() as i32;
            len.write_to_buf(buf);
            buf.put_slice(self);
        }
    }
}
