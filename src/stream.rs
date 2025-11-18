use std::{
    io::{Read, Write},
    net::TcpStream,
};

use bytes::{Buf, Bytes, BytesMut};

struct Response {
    message_size: i32,
    correlation_id: i32,
}

#[derive(Debug)]
struct RequestHeaderv2 {
    message_size: i32,
    api_key: i16,
    api_version: i16,
    correlation_id: i32,
    client_id: Vec<u8>,
}

impl RequestHeaderv2 {
    fn read_from_stream(stream: &mut TcpStream) -> Self {
        let mut req = RequestHeaderv2 {
            message_size: parse_be_i32_from_stream(stream),
            api_key: parse_be_i16_from_stream(stream),
            api_version: parse_be_i16_from_stream(stream),
            correlation_id: parse_be_i32_from_stream(stream),
            client_id: Vec::new(),
        };
        // let mut empty = Vec::new();
        // let _ = stream.read_to_end(&mut empty).unwrap();
        // req.client_id = empty;
        req
    }
}

impl Response {
    fn write_to_stream(&self, stream: &mut TcpStream) {
        stream
            .write_all(&self.message_size.to_be_bytes())
            .expect("message out");
        stream
            .write_all(&self.correlation_id.to_be_bytes())
            .expect("message out");
    }
}

pub fn handle_stream(stream: &mut TcpStream) {
    let request = RequestHeaderv2::read_from_stream(stream);
    let res = Response {
        message_size: 0,
        correlation_id: request.correlation_id,
    };
    res.write_to_stream(stream);
}

fn parse_be_i32_from_stream(stream: &mut TcpStream) -> i32 {
    const SIZE: usize = size_of::<i32>();
    let mut buf = [0u8; SIZE];
    stream.read_exact(&mut buf).unwrap();
    i32::from_be_bytes(buf)
}
fn parse_be_i16_from_stream(stream: &mut TcpStream) -> i16 {
    const SIZE: usize = size_of::<i16>();
    let mut buf = [0u8; SIZE];
    stream.read_exact(&mut buf).unwrap();
    i16::from_be_bytes(buf)
}

// macro_rules! read_be_num {
//     ($num:ty,$name:ident) => {
//         fn $name(input: &mut &[u8]) -> $num {
//             let (int_bytes, rest) = input.split_at(size_of::<$num>());
//             *input = rest;
//             <$num>::from_be_bytes(int_bytes.try_into().unwrap())
//         }
//     };
// }
// read_be_num!(i32, read_be_i32);
// read_be_num!(i16, read_be_i16);
