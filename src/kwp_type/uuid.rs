use std::io::Read;

use crate::kwp_type::{KwpRead, KwpWrite};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Uuid(pub u128);

impl std::ops::Deref for Uuid {
    type Target = u128;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl KwpRead for Uuid {
    fn parse(input: &mut &[u8]) -> std::io::Result<Self> {
        let mut buf = [0u8; 16];
        input.read_exact(&mut buf)?;
        Ok(Self(u128::from_be_bytes(buf)))
    }
}

impl KwpWrite for Uuid {
    fn message_size(&self) -> i32 {
        16
    }
    fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
        buf.put_slice(&self.to_be_bytes());
    }
}
