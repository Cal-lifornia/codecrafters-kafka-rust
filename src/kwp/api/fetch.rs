use kafka_macro::{KwpRead, KwpWrite};

use crate::{
    cluster_metadata::{Record, KAFKA_CLUSTER_METADATA},
    kwp::{
        kwp_type::{CompactArray, CompactString, Uuid},
        response::KwpResponseBody,
    },
};

#[derive(KwpRead)]
#[allow(unused)]
pub struct FetchRequest {
    max_wait_ms: i32,
    min_bytes: i32,
    max_bytes: i32,
    isolation_level: i8,
    session_id: i32,
    session_epoch: i32,
    topics: CompactArray<FetchRequestTopic>,
    forgotten_topics: CompactArray<FetchRequestForgottenTopics>,
    rack_id: CompactString,
    tagged_fields: i8,
}

#[derive(KwpRead)]
#[allow(unused)]
pub struct FetchRequestTopic {
    topic_uuid: Uuid,
    partitions: CompactArray<FetchRequestPartition>,
    tagged_fields: i8,
}

#[derive(KwpRead)]
#[allow(unused)]
pub struct FetchRequestPartition {
    partition: i32,
    current_leader_epoch: i32,
    fetch_offset: i64,
    last_fetched_epoch: i32,
    log_start_offset: i64,
    partition_max_bytes: i32,
    tagged_fields: i8,
}

#[derive(KwpRead)]
#[allow(unused)]
pub struct FetchRequestForgottenTopics {
    topic_id: Uuid,
    partitions: CompactArray<i32>,
    tagged_fields: i8,
}

#[derive(KwpWrite)]
pub struct FetchResponse {
    throttle_time_ms: i32,
    error_code: i16,
    session_id: i32,
    responses: CompactArray<FetchResponseTopic>,
    tagged_fields: i8,
}

impl KwpResponseBody for FetchResponse {}

#[derive(KwpWrite)]
pub struct FetchResponseTopic {
    topic_id: Uuid,
    partitions: CompactArray<FetchResponsePartition>,
    tagged_fields: i8,
}

#[derive(KwpWrite)]
pub struct FetchResponsePartition {
    partition_index: i32,
    error_code: i16,
    high_watermark: i64,
    last_stable_offset: i64,
    log_start_offset: i64,
    aborted_transactions: CompactArray<FetchResponseAbortedTransactions>,
    preferred_read_replica: i32,
    records: CompactArray<Record>,
    tagged_fields: i8,
}

#[derive(KwpWrite)]
pub struct FetchResponseAbortedTransactions {
    producer_id: i64,
    first_offset: i64,
    tagged_fields: i8,
}

impl From<FetchRequest> for FetchResponse {
    fn from(value: FetchRequest) -> Self {
        let metadata = &KAFKA_CLUSTER_METADATA;
        let responses: Vec<FetchResponseTopic> = value
            .topics
            .iter()
            .map(|topic| {
                if let Some(record_topic) = metadata.get_topic_from_uuid(&topic.topic_uuid) {
                    let partitions: Vec<FetchResponsePartition> = metadata
                        .get_partition_id(&record_topic.topic_uuid)
                        .iter()
                        .enumerate()
                        .map(|(idx, _partition)| FetchResponsePartition {
                            partition_index: idx as i32,
                            error_code: 0,
                            high_watermark: 0,
                            last_stable_offset: 0,
                            log_start_offset: 0,
                            aborted_transactions: vec![].into(),
                            preferred_read_replica: 0,
                            records: vec![].into(),
                            tagged_fields: 0,
                        })
                        .collect();
                    FetchResponseTopic {
                        topic_id: record_topic.topic_uuid,
                        partitions: partitions.into(),
                        tagged_fields: 0,
                    }
                } else {
                    FetchResponseTopic {
                        topic_id: topic.topic_uuid.clone(),
                        partitions: CompactArray::from(vec![FetchResponsePartition {
                            partition_index: 0,
                            error_code: 100,
                            high_watermark: 0,
                            last_stable_offset: 0,
                            log_start_offset: 0,
                            aborted_transactions: vec![].into(),
                            preferred_read_replica: 0,
                            records: vec![].into(),
                            tagged_fields: 0,
                        }]),
                        tagged_fields: 0,
                    }
                }
            })
            .collect();
        Self {
            throttle_time_ms: 0,
            error_code: 0,
            session_id: 0,
            responses: responses.into(),
            tagged_fields: 0,
        }
    }
}
