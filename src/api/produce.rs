use std::{fs::File, io::Write, ops::Deref};

use bytes::{BufMut, Bytes};
use kafka_macro::{KwpRead, KwpWrite};

use crate::{
    kwp_type::{
        CompactArray, CompactNullableBytes, CompactNullableString, CompactString, KwpWrite,
    },
    records::{RecordBatch, KAFKA_CLUSTER_METADATA},
    response::KwpResponseBody,
};

#[derive(KwpRead, Debug, Clone)]
#[allow(unused)]
pub struct ProduceRequest {
    transactional_id: CompactNullableString,
    acks: i16,
    timeout_ms: i32,
    topic_data: CompactArray<ProduceRequestTopic>,
    tagged_fields: i8,
}

#[derive(KwpRead, Debug, Clone)]
#[allow(unused)]
pub struct ProduceRequestTopic {
    name: CompactString,
    partition_data: CompactArray<ProduceRequestPartitionData>,
    tagged_fields: i8,
}

#[derive(KwpRead, Debug, Clone)]
#[allow(unused)]
pub struct ProduceRequestPartitionData {
    index: i32,
    records: CompactNullableBytes,
    tagged_fields: i8,
}

#[derive(KwpWrite, Debug, Clone)]
pub struct ProduceResponse {
    responses: CompactArray<ProduceResponseItem>,
    throttle_time_ms: i32,
    tagged_fields: i8,
}

impl KwpResponseBody for ProduceResponse {}

#[derive(KwpWrite, Debug, Clone)]
pub struct ProduceResponseItem {
    name: CompactString,
    partition_responses: CompactArray<ProduceResponsePartition>,
    tagged_fields: i8,
}

#[derive(KwpWrite, Debug, Clone)]
pub struct ProduceResponsePartition {
    index: i32,
    error_code: i16,
    base_offset: i64,
    log_append_time_ms: i64,
    log_start_offset: i64,
    record_errors: CompactArray<ProduceResponseRecordError>,
    error_message: CompactNullableString,
    tagged_fields: i8,
}

impl ProduceResponsePartition {
    fn unknown(index: i32) -> Self {
        ProduceResponsePartition {
            index,
            error_code: 3,
            base_offset: -1,
            log_append_time_ms: -1,
            log_start_offset: -1,
            record_errors: vec![].into(),
            error_message: Bytes::new().into(),
            tagged_fields: 0,
        }
    }
}

#[derive(KwpWrite, Debug, Clone)]
pub struct ProduceResponseRecordError {
    batch_index: i32,
    batch_index_error_message: CompactNullableString,
    tagged_fields: i8,
}

impl From<ProduceRequest> for ProduceResponse {
    fn from(value: ProduceRequest) -> Self {
        let metadata = &KAFKA_CLUSTER_METADATA;
        let responses: Vec<ProduceResponseItem> = value
            .topic_data
            .iter()
            .map(|topic| {
                let partition_responses: Vec<ProduceResponsePartition> = topic
                    .partition_data
                    .iter()
                    .map(|partition| {
                        let mut out = ProduceResponsePartition::unknown(partition.index);
                        if let Some(topic_rec) = metadata.get_topic_from_name(&topic.name) {
                            if let Some(_partition_rec) = metadata
                                .get_partition_record(&topic_rec.topic_uuid, partition.index)
                            {
                                let file_path = format!(
                                    "/tmp/kraft-combined-logs/{}-{}/00000000000000000000.log",
                                    String::from_utf8(topic_rec.topic_name.to_vec())
                                        .expect("valid utf-8"),
                                    partition.index
                                );
                                let mut file = File::options()
                                    .write(true)
                                    .truncate(true)
                                    .create(true)
                                    .open(file_path)
                                    .expect("open file");
                                let mut buf = Vec::new();
                                buf.put_slice(partition.records.deref());
                                file.write_all(&buf).expect("valid write");
                                out = ProduceResponsePartition {
                                    index: partition.index,
                                    error_code: 0,
                                    base_offset: 0,
                                    log_append_time_ms: -1,
                                    log_start_offset: 0,
                                    record_errors: vec![].into(),
                                    error_message: Bytes::new().into(),
                                    tagged_fields: 0,
                                }
                            }
                        }
                        out
                    })
                    .collect();
                ProduceResponseItem {
                    name: topic.name.clone(),
                    partition_responses: partition_responses.into(),
                    tagged_fields: 0,
                }
            })
            .collect();
        Self {
            responses: responses.into(),
            throttle_time_ms: 0,
            tagged_fields: 0,
        }
    }
}
