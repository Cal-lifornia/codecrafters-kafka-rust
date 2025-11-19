pub trait KwpType: Sized {
    // Get the size of the type on each field including fields which when empty takes up one byte ie i8
    fn message_size(&self) -> i32;
    fn write_to_stream(&self, stream: &mut impl std::io::Write) -> std::io::Result<()>;
}

pub trait KwpResponseBody: KwpType {}

pub trait KwpResponseHeader: KwpType {}

impl KwpType for i8 {
    fn message_size(&self) -> i32 {
        1
    }
    fn write_to_stream(&self, stream: &mut impl std::io::Write) -> std::io::Result<()> {
        stream.write_all(&self.to_be_bytes())?;
        stream.flush()?;
        Ok(())
    }
}

impl KwpType for i16 {
    fn message_size(&self) -> i32 {
        2
    }
    fn write_to_stream(&self, stream: &mut impl std::io::Write) -> std::io::Result<()> {
        stream.write_all(&self.to_be_bytes())?;
        stream.flush()?;
        Ok(())
    }
}

impl KwpType for i32 {
    fn message_size(&self) -> i32 {
        4
    }
    fn write_to_stream(&self, stream: &mut impl std::io::Write) -> std::io::Result<()> {
        stream.write_all(&self.to_be_bytes())?;
        stream.flush()?;
        Ok(())
    }
}
