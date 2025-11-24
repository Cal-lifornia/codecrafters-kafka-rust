use crate::kwp::{
    kwp_type::{KwpRead, KwpString},
    response::KwpResponseBody,
};

pub struct DescribeTopicPartitionRequest {
    topics: Vec<TopicRequest>,
    tagged_fields: i8,
}

impl KwpRead for DescribeTopicPartitionRequest {
    fn parse(input: &mut &[u8]) -> std::io::Result<Self> {
        Ok(Self {
            topics: KwpRead::parse(input)?,
            tagged_fields: KwpRead::parse(input)?,
        })
    }
}

pub struct TopicRequest {
    name: KwpString,
    tagged_fields: i8,
}

impl KwpRead for TopicRequest {
    fn parse(input: &mut &[u8]) -> std::io::Result<Self> {
        Ok(Self {
            name: KwpRead::parse(input)?,
            tagged_fields: KwpRead::parse(input)?,
        })
    }
}

pub struct DescribeTopicPartitionResponse {
    throttle_time_ms: i32,
}
