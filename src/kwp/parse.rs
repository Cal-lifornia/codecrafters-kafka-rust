pub trait ParseBytes: Sized {
    fn parse(input: &mut impl std::io::Read) -> Result<Self, Box<dyn std::error::Error>>;
}

impl ParseBytes for i32 {
    fn parse(input: &mut impl std::io::Read) -> Result<Self, Box<dyn std::error::Error>> {
        const SIZE: usize = size_of::<i32>();
        let mut buf = [0u8; SIZE];
        input.read_exact(&mut buf)?;
        Ok(i32::from_be_bytes(buf))
    }
}

impl ParseBytes for i16 {
    fn parse(input: &mut impl std::io::Read) -> Result<Self, Box<dyn std::error::Error>> {
        const SIZE: usize = size_of::<i16>();
        let mut buf = [0u8; SIZE];
        input.read_exact(&mut buf)?;
        Ok(i16::from_be_bytes(buf))
    }
}
