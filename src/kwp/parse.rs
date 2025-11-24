use async_trait::async_trait;
use tokio::io::AsyncReadExt;

#[async_trait]
pub trait AsyncParseReader: Sized {
    async fn parse<W: tokio::io::AsyncRead + Unpin + Send>(input: &mut W) -> std::io::Result<Self>;
}

#[async_trait]
impl AsyncParseReader for i32 {
    async fn parse<W: tokio::io::AsyncRead + Unpin + Send>(input: &mut W) -> std::io::Result<Self> {
        const SIZE: usize = size_of::<i32>();
        let mut buf = [0u8; SIZE];
        input.read_exact(&mut buf).await?;
        Ok(i32::from_be_bytes(buf))
    }
}

#[async_trait]
impl AsyncParseReader for i16 {
    async fn parse<W: tokio::io::AsyncRead + Unpin + Send>(input: &mut W) -> std::io::Result<Self> {
        const SIZE: usize = size_of::<i16>();
        let mut buf = [0u8; SIZE];
        input.read_exact(&mut buf).await?;
        Ok(i16::from_be_bytes(buf))
    }
}

pub trait ParseReader: Sized {
    fn parse(input: &mut &[u8]) -> std::io::Result<Self>;
}

impl ParseReader for i16 {
    fn parse(input: &mut &[u8]) -> std::io::Result<Self> {
        let (split, rest) = input.split_at(size_of::<i16>());
        *input = rest;
        Ok(i16::from_be_bytes(split.try_into().expect("valid i32")))
    }
}

impl ParseReader for i32 {
    fn parse(input: &mut &[u8]) -> std::io::Result<Self> {
        let (split, rest) = input.split_at(size_of::<i32>());
        *input = rest;
        Ok(i32::from_be_bytes(split.try_into().expect("valid i32")))
    }
}
