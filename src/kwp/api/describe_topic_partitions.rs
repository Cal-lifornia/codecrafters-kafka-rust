use std::ops::Deref;

use kafka_macro::{KwpRead, KwpWrite};

use crate::{
    cluster_metadata::KAFKA_CLUSTER_METADATA,
    kwp::{
        kwp_type::{CompactArray, CompactString, Uuid},
        response::KwpResponseBody,
    },
};

#[derive(KwpRead)]
pub struct DescribeTopicPartitionRequest {
    topics: CompactArray<TopicRequest>,
    #[allow(unused)]
    tagged_fields: i8,
}

#[derive(KwpRead)]
pub struct TopicRequest {
    name: CompactString,
    #[allow(unused)]
    tagged_fields: i8,
}

#[derive(KwpWrite)]
pub struct DescribeTopicPartitionResponse {
    throttle_time_ms: i32,
    topics: CompactArray<TopicResponse>,
    next_cursor: i8,
    tag_buffer: u8,
}

impl KwpResponseBody for DescribeTopicPartitionResponse {}

impl From<DescribeTopicPartitionRequest> for DescribeTopicPartitionResponse {
    fn from(value: DescribeTopicPartitionRequest) -> Self {
        let metadata = &KAFKA_CLUSTER_METADATA;
        // println!("METADATA {:#?}", metadata.deref());
        let topic_response: Vec<TopicResponse> = value
            .topics
            .iter()
            .map(|topic| {
                if let Some(topic_record) = metadata.get_topic(&topic.name) {
                    // println!("VALID TOPIC; TOPIC_UUID: {:#x}", *topic_record.topic_uuid);
                    let partitions: Vec<TopicPartition> = metadata
                        .get_partition_id(&topic_record.topic_uuid)
                        .iter()
                        .enumerate()
                        .map(|(idx, partition)| TopicPartition {
                            error_code: 0,
                            partition_index: idx as i32,
                            leader_id: partition.leader,
                            leader_epoch: partition.leader_epoch,
                            replica_nodes: partition.replica_array.clone(),
                            isr_nodes: partition.in_sync_replica_array.clone(),
                            eligible_leader_replicas: vec![].into(),
                            last_known_elr: vec![].into(),
                            offline_replicas: vec![].into(),
                            tag_buffer: 0,
                        })
                        .collect();
                    TopicResponse {
                        error_code: 0,
                        topic_name: topic_record.topic_name,
                        topic_id: topic_record.topic_uuid,
                        is_internal: false,
                        partitions: partitions.into(),
                        topic_authorized_operations: 0,
                        tag_buffer: 0,
                    }
                } else {
                    TopicResponse::unknown_topic(topic.name.clone())
                }
            })
            .collect();
        Self {
            throttle_time_ms: 0,
            topics: topic_response.into(),
            next_cursor: -1,
            tag_buffer: 0,
        }
    }
}

#[derive(KwpWrite)]
pub struct TopicResponse {
    error_code: i16,
    topic_name: CompactString,
    topic_id: Uuid,
    is_internal: bool,
    partitions: CompactArray<TopicPartition>,
    topic_authorized_operations: i32,
    tag_buffer: u8,
}

impl TopicResponse {
    pub fn unknown_topic(name: CompactString) -> Self {
        Self {
            error_code: 3,
            topic_name: name,
            topic_id: Uuid(0),
            is_internal: false,
            partitions: vec![].into(),
            topic_authorized_operations: 0,
            tag_buffer: 0,
        }
    }
}

#[derive(KwpWrite)]
pub struct TopicPartition {
    error_code: i16,
    partition_index: i32,
    leader_id: i32,
    leader_epoch: i32,
    replica_nodes: CompactArray<i32>,
    isr_nodes: CompactArray<i32>,
    eligible_leader_replicas: CompactArray<i32>,
    last_known_elr: CompactArray<i32>,
    offline_replicas: CompactArray<i32>,
    tag_buffer: u8,
}

// impl KwpWrite for DescribeTopicPartitionResponse {
//     fn message_size(&self) -> i32 {
//         self.throttle_time_ms.message_size()
//             + self.topics.message_size()
//             + self.next_cursor.message_size()
//             + self.tag_buffer.message_size()
//     }
//     fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
//         self.throttle_time_ms.write_to_buf(buf);
//         self.topics.write_to_buf(buf);
//         self.next_cursor.write_to_buf(buf);
//         self.tag_buffer.write_to_buf(buf);
//     }
// }
// impl KwpWrite for TopicResponse {
//     fn message_size(&self) -> i32 {
//         self.error_code.message_size()
//             + self.topic_name.message_size()
//             + self.topic_id.message_size()
//             + self.is_internal.message_size()
//             + self.partitions.message_size()
//             + self.topic_authorized_operations.message_size()
//             + self.tag_buffer.message_size()
//     }

//     fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
//         self.error_code.write_to_buf(buf);
//         self.topic_name.write_to_buf(buf);
//         self.topic_id.write_to_buf(buf);
//         self.is_internal.write_to_buf(buf);
//         self.partitions.write_to_buf(buf);
//         self.topic_authorized_operations.write_to_buf(buf);
//         self.tag_buffer.write_to_buf(buf);
//     }
// }
