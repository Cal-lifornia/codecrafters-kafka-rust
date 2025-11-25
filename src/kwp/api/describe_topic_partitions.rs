use crate::kwp::{
    kwp_type::{CompactString, KwpRead, KwpString, KwpWrite, Uuid},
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
    name: CompactString,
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
    topics: Vec<TopicResponse>,
    next_cursor: i8,
    tag_buffer: u8,
}

impl KwpResponseBody for DescribeTopicPartitionResponse {}

impl KwpWrite for DescribeTopicPartitionResponse {
    fn message_size(&self) -> i32 {
        self.throttle_time_ms.message_size()
            + self.topics.message_size()
            + self.next_cursor.message_size()
            + self.tag_buffer.message_size()
    }
    fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
        self.throttle_time_ms.write_to_buf(buf);
        self.topics.write_to_buf(buf);
        self.next_cursor.write_to_buf(buf);
        self.tag_buffer.write_to_buf(buf);
    }
}

impl From<DescribeTopicPartitionRequest> for DescribeTopicPartitionResponse {
    fn from(value: DescribeTopicPartitionRequest) -> Self {
        let topics: Vec<TopicResponse> = value
            .topics
            .iter()
            .map(|topic| TopicResponse::unknown_topic(topic.name.clone()))
            .collect();
        Self {
            throttle_time_ms: 0,
            topics,
            next_cursor: -1,
            tag_buffer: 0,
        }
    }
}

pub struct TopicResponse {
    error_code: i16,
    topic_name: CompactString,
    topic_id: Uuid,
    is_internal: bool,
    partitions: Vec<i32>,
    topic_authorized_operations: i32,
    tag_buffer: u8,
}

impl KwpWrite for TopicResponse {
    fn message_size(&self) -> i32 {
        self.error_code.message_size()
            + self.topic_name.message_size()
            + self.topic_id.message_size()
            + self.is_internal.message_size()
            + self.partitions.message_size()
            + self.topic_authorized_operations.message_size()
            + self.tag_buffer.message_size()
    }

    fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
        self.error_code.write_to_buf(buf);
        self.topic_name.write_to_buf(buf);
        self.topic_id.write_to_buf(buf);
        self.is_internal.write_to_buf(buf);
        self.partitions.write_to_buf(buf);
        self.topic_authorized_operations.write_to_buf(buf);
        self.tag_buffer.write_to_buf(buf);
    }
}

impl TopicResponse {
    pub fn unknown_topic(name: CompactString) -> Self {
        Self {
            error_code: 3,
            topic_name: name,
            topic_id: Uuid(0),
            is_internal: false,
            partitions: vec![],
            topic_authorized_operations: 0,
            tag_buffer: 0,
        }
    }
}
