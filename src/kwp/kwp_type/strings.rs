use std::io::Read;

use bytes::{Bytes, BytesMut};

use crate::kwp::kwp_type::{KwpRead, KwpWrite};

#[derive(Debug, Clone)]
pub struct CompactString(Bytes);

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
        let mut buf = BytesMut::with_capacity(len as usize);
        input.read_exact(&mut buf)?;
        Ok(Self(buf.into()))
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
        let len = u8::parse(input)? - 1;
        let mut buf = BytesMut::with_capacity(len as usize);
        input.read_exact(&mut buf)?;
        Ok(Self(buf.into()))
    }
}

impl KwpWrite for CompactString {
    fn message_size(&self) -> i32 {
        (self.len() as i32) + 1
    }
    fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
        let len = (self.len() as u8) + 1;
        len.write_to_buf(buf);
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
        let mut buf = BytesMut::with_capacity(len as usize);
        input.read_exact(&mut buf)?;
        Ok(Self(buf.into()))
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
