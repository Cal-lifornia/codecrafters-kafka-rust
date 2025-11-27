use std::io::Read;

pub trait KwpRead: Sized {
    fn parse(input: &mut &[u8]) -> std::io::Result<Self>;
}

impl<T: KwpRead> KwpRead for Vec<T> {
    fn parse(input: &mut &[u8]) -> std::io::Result<Self> {
        let len = u8::parse(input)?.saturating_sub(1);
        // println!("VEC_LEN: {len}");
        let mut out = vec![];
        for _ in 0..len {
            out.push(T::parse(input)?);
        }
        Ok(out)
    }
}

impl KwpRead for bool {
    fn parse(input: &mut &[u8]) -> std::io::Result<Self> {
        let mut buf = [0u8; 1];
        input.read_exact(&mut buf)?;
        if buf[0] == 0 {
            Ok(false)
        } else {
            Ok(true)
        }
    }
}

macro_rules! kwp_read_num {
    ($num_str:expr, $num:ty) => {
        impl KwpRead for $num {
            fn parse(input: &mut &[u8]) -> std::io::Result<Self> {
                let (split, rest) = input.split_at(size_of::<$num>());
                *input = rest;
                Ok(<$num>::from_be_bytes(
                    split
                        .try_into()
                        .expect(format!("valid {}", $num_str).as_str()),
                ))
            }
        }
    };
}

kwp_read_num!("u8", u8);
kwp_read_num!("i8", i8);
kwp_read_num!("i16", i16);
kwp_read_num!("i32", i32);
kwp_read_num!("i64", i64);
