use std::{fs::File, io::Read, ops::Deref, path::PathBuf, sync::LazyLock};

use kafka_macro::{KwpRead, KwpWrite};

use crate::kwp_type::{CompactArray, CompactString, KwpArray, KwpRead, KwpVarInt, KwpWrite, Uuid};

pub static KAFKA_CLUSTER_METADATA: LazyLock<BatchRecordSet> = LazyLock::new(|| {
    BatchRecordSet::open_log_file(
        "/tmp/kraft-combined-logs/__cluster_metadata-0/00000000000000000000.log",
    )
    .expect("valid log file")
});

#[derive(Debug)]
pub struct BatchRecordSet(Vec<RecordBatch>);

impl FromIterator<RecordBatch> for BatchRecordSet {
    fn from_iter<T: IntoIterator<Item = RecordBatch>>(iter: T) -> Self {
        Self(iter.into_iter().collect())
    }
}
impl<'a> FromIterator<&'a RecordBatch> for BatchRecordSet {
    fn from_iter<T: IntoIterator<Item = &'a RecordBatch>>(iter: T) -> Self {
        Self(iter.into_iter().cloned().collect())
    }
}

impl KwpRead for BatchRecordSet {
    fn parse(input: &mut &[u8]) -> std::io::Result<Self> {
        let mut out: Vec<RecordBatch> = vec![];
        while !input.is_empty() {
            out.push(KwpRead::parse(input)?);
        }
        out.sort_by(|a, b| a.base_offset.cmp(&b.base_offset));
        Ok(Self(out))
    }
}

impl BatchRecordSet {
    pub fn records(&self) -> Vec<RecordBatch> {
        self.0.clone()
    }
    pub fn open_log_file(path: impl Into<PathBuf>) -> std::io::Result<Self> {
        let mut log = File::open(path.into())?;
        let mut buf = vec![];
        let n = log.read_to_end(&mut buf).expect("valid read");
        let metadata = &mut &buf[0..n];
        Self::parse(metadata)
    }
    pub fn get_topic_from_uuid(&self, topic_uuid: &Uuid) -> Option<TopicRecord> {
        let mut out = None::<TopicRecord>;
        for batch in &self.0 {
            for record in &*batch.records {
                if let RecordKind::Topic(topic) = &record.value.kind {
                    if topic_uuid.deref() == topic.topic_uuid.deref() {
                        out = Some(topic.clone());
                        break;
                    }
                }
            }
        }
        out
    }
    pub fn get_topic_from_name(&self, topic_name: &CompactString) -> Option<TopicRecord> {
        let mut out = None::<TopicRecord>;
        for batch in &self.0 {
            for record in &*batch.records {
                if let RecordKind::Topic(topic) = &record.value.kind {
                    if topic_name.deref() == topic.topic_name.deref() {
                        out = Some(topic.clone());
                        break;
                    }
                }
            }
        }
        out
    }
    pub fn get_partition_from_topic_id(&self, topic_uuid: &Uuid) -> Vec<PartitionRecord> {
        let mut out: Vec<PartitionRecord> = vec![];
        for batch in &self.0 {
            for record in batch.records.deref() {
                if let RecordKind::Partition(partition) = &record.value.kind {
                    if topic_uuid.deref() == partition.topic_uuid.deref() {
                        out.push(partition.clone());
                    }
                }
            }
        }
        out
    }
    pub fn get_partition_record(&self, topic_uuid: &Uuid, index: i32) -> Option<PartitionRecord> {
        let mut out = None::<PartitionRecord>;
        for batch in &self.0 {
            for record in batch.records.deref() {
                if let RecordKind::Partition(partition) = &record.value.kind {
                    if topic_uuid.deref() == partition.topic_uuid.deref()
                        && index == partition.partition_id
                    {
                        out = Some(partition.clone());
                        break;
                    }
                }
            }
        }
        out
    }
}

/// From the Kafka Metadata Log File https://binspec.org/kafka-cluster-metadata
#[derive(KwpRead, Debug, KwpWrite, Clone)]
pub struct RecordBatch {
    pub base_offset: i64,
    pub batch_length: i32,
    pub partition_leader_epoch: i32,
    pub magic_byte: i8,
    pub crc: i32,
    pub attributes: i16,
    pub last_offset_delta: i32,
    // Unix timestamp in ms
    pub base_timestamp: i64,
    // Unix timestamp in ms
    pub max_timestamp: i64,
    pub producer_id: i64,
    pub producer_epoch: i16,
    pub base_sequence: i32,
    // records_length: i32,
    pub records: KwpArray<Record>,
}

#[derive(KwpRead, Debug, KwpWrite, Clone)]
pub struct Record {
    pub length: KwpVarInt,
    // Unused, so can just be the default
    pub attributes: i8,
    pub timestamp_delta: KwpVarInt,
    pub offset_delta: KwpVarInt,
    pub key: CompactArray<u8>,
    pub value: RecordValue,
    pub headers: u8,
}

#[derive(Debug, KwpWrite, Clone)]
pub struct RecordValue {
    pub value_length: KwpVarInt,
    pub frame_version: i8,
    pub r_type: i8,
    pub version: i8,
    pub kind: RecordKind,
}

impl KwpRead for RecordValue {
    fn parse(input: &mut &[u8]) -> std::io::Result<Self> {
        let value_length = KwpVarInt::parse(input)?;
        let frame_version = i8::parse(input)?;
        let r_type = i8::parse(input)?;
        let version = i8::parse(input)?;
        let kind = match r_type {
            12 => RecordKind::Feature(FeatureLevelRecord::parse(input)?),
            2 => RecordKind::Topic(TopicRecord::parse(input)?),
            3 => RecordKind::Partition(PartitionRecord::parse(input)?),
            n => {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    format!("invalid record type: {n}"),
                ));
                // println!("invalid record type: {n}");
                // let size = *value_length as i32
                //     - r_type.message_size()
                //     - frame_version.message_size()
                //     - version.message_size();
                // let (split, rest) = input.split_at(size as usize);
                // *input = rest;
                // RecordKind::Bytes(bytes::Bytes::copy_from_slice(split))
            }
        };
        Ok(Self {
            value_length,
            frame_version,
            r_type,
            version,
            kind,
        })
    }
}

#[derive(Debug, Clone)]
pub enum RecordKind {
    Feature(FeatureLevelRecord),
    Topic(TopicRecord),
    Partition(PartitionRecord),
    Bytes(bytes::Bytes),
}

impl KwpWrite for RecordKind {
    fn message_size(&self) -> i32 {
        match self {
            RecordKind::Feature(feature) => feature.message_size(),
            RecordKind::Topic(topic_record) => topic_record.message_size(),
            RecordKind::Partition(partition) => partition.message_size(),
            RecordKind::Bytes(out) => out.len() as i32,
        }
    }
    fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
        match self {
            RecordKind::Feature(feature) => feature.write_to_buf(buf),
            RecordKind::Topic(topic_record) => topic_record.write_to_buf(buf),
            RecordKind::Partition(partition) => partition.write_to_buf(buf),
            RecordKind::Bytes(out) => buf.put_slice(out),
        }
    }
}

#[derive(KwpRead, Debug, KwpWrite, Clone)]
pub struct FeatureLevelRecord {
    pub name: CompactString,
    pub feature_level: i16,
    pub tagged_fields: i8,
}

#[derive(KwpRead, Debug, Clone, KwpWrite)]
pub struct TopicRecord {
    pub topic_name: CompactString,
    pub topic_uuid: Uuid,
    pub tagged_fields: i8,
}

#[derive(KwpRead, Debug, Clone, KwpWrite)]
pub struct PartitionRecord {
    pub partition_id: i32,
    pub topic_uuid: Uuid,
    pub replica_array: CompactArray<i32>,
    pub in_sync_replica_array: CompactArray<i32>,
    pub removing_replica_array: CompactArray<i32>,
    pub adding_replica_array: CompactArray<i32>,
    pub leader: i32,
    pub leader_epoch: i32,
    pub partition_epoch: i32,
    pub directories: CompactArray<Uuid>,
    pub tagged_fields: i8,
}
