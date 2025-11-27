use kafka_macro::{KwpRead, KwpWrite};

use crate::{
    cluster_metadata::{PartitionRecord, KAFKA_CLUSTER_METADATA},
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
    topics: CompactArray<DtpResponseTopic>,
    next_cursor: i8,
    tag_buffer: u8,
}

impl KwpResponseBody for DescribeTopicPartitionResponse {}

impl From<DescribeTopicPartitionRequest> for DescribeTopicPartitionResponse {
    fn from(value: DescribeTopicPartitionRequest) -> Self {
        let metadata = &KAFKA_CLUSTER_METADATA;
        // println!("METADATA {:#?}", metadata.deref());
        let mut topic_response: Vec<DtpResponseTopic> = value
            .topics
            .iter()
            .map(|topic| {
                if let Some(topic_record) = metadata.get_topic_from_name(&topic.name) {
                    // println!("VALID TOPIC; TOPIC_UUID: {:#x}", *topic_record.topic_uuid);
                    let partitions: Vec<DtpPartition> = FromIterator::from_iter(
                        metadata.get_partition_id(&topic_record.topic_uuid),
                    );
                    DtpResponseTopic {
                        error_code: 0,
                        topic_name: topic_record.topic_name,
                        topic_id: topic_record.topic_uuid,
                        is_internal: false,
                        partitions: partitions.into(),
                        topic_authorized_operations: 0,
                        tag_buffer: 0,
                    }
                } else {
                    DtpResponseTopic::unknown_topic(topic.name.clone())
                }
            })
            .collect();
        topic_response.sort_by(|a, b| {
            let a_str = String::from_utf8(a.topic_name.to_vec()).expect("valid utf-8");
            let b_str = String::from_utf8(b.topic_name.to_vec()).expect("valid utf-8");
            a_str.cmp(&b_str)
        });
        Self {
            throttle_time_ms: 0,
            topics: topic_response.into(),
            next_cursor: -1,
            tag_buffer: 0,
        }
    }
}

#[derive(KwpWrite)]
pub struct DtpResponseTopic {
    error_code: i16,
    topic_name: CompactString,
    topic_id: Uuid,
    is_internal: bool,
    partitions: CompactArray<DtpPartition>,
    topic_authorized_operations: i32,
    tag_buffer: u8,
}

impl DtpResponseTopic {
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
pub struct DtpPartition {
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

impl FromIterator<PartitionRecord> for Vec<DtpPartition> {
    fn from_iter<T: IntoIterator<Item = PartitionRecord>>(iter: T) -> Self {
        iter.into_iter()
            .enumerate()
            .map(|(idx, partition)| DtpPartition {
                error_code: 0,
                partition_index: idx as i32,
                leader_id: partition.leader,
                leader_epoch: partition.leader_epoch,
                replica_nodes: partition.replica_array,
                isr_nodes: partition.in_sync_replica_array,
                eligible_leader_replicas: vec![].into(),
                last_known_elr: vec![].into(),
                offline_replicas: vec![].into(),
                tag_buffer: 0,
            })
            .collect()
    }
}
