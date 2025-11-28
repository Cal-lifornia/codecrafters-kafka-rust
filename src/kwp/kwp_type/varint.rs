use integer_encoding::{VarInt, VarIntReader};

use crate::kwp::kwp_type::{KwpRead, KwpWrite};

#[derive(Debug, Clone)]
pub struct KwpVarInt(isize);

impl From<isize> for KwpVarInt {
    fn from(value: isize) -> Self {
        Self(value)
    }
}

impl std::ops::Deref for KwpVarInt {
    type Target = isize;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
#[derive(Debug)]
pub struct KwpVarUInt(usize);

impl std::ops::Deref for KwpVarUInt {
    type Target = usize;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<usize> for KwpVarUInt {
    fn from(value: usize) -> Self {
        Self(value)
    }
}

impl KwpRead for KwpVarInt {
    fn parse(input: &mut &[u8]) -> std::io::Result<Self> {
        input.read_varint::<isize>().map(|varint| varint.into())
    }
}

impl KwpWrite for KwpVarInt {
    fn message_size(&self) -> i32 {
        self.required_space() as i32
    }
    fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
        buf.put_slice(&self.encode_var_vec());
    }
}

impl KwpRead for KwpVarUInt {
    fn parse(input: &mut &[u8]) -> std::io::Result<Self> {
        input.read_varint::<usize>().map(|varint| varint.into())
    }
}

impl KwpWrite for KwpVarUInt {
    fn message_size(&self) -> i32 {
        self.required_space() as i32
    }
    fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
        buf.put_slice(&self.encode_var_vec());
    }
}
