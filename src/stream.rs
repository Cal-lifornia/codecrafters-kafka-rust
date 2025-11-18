use std::{
    io::{Read, Write},
    net::TcpStream,
};

struct Message {
    message: u32,
    correlation_id: u32,
}

impl Message {
    fn write_to_stream(&self, stream: &mut TcpStream) {
        stream
            .write_all(&self.message.to_be_bytes())
            .expect("message out");
        stream
            .write_all(&self.correlation_id.to_be_bytes())
            .expect("message out");
    }
}

pub fn handle_stream(stream: &mut TcpStream) {
    let mut buf = Vec::new();
    let _ = stream.read(&mut buf);
    // let out = BytesMut::new();
    let message = Message {
        message: 0,
        correlation_id: 7,
    };
    message.write_to_stream(stream);
}
