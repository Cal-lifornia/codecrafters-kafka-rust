use std::sync::LazyLock;

pub struct KafkaApi {
    pub name: &'static str,
    pub key_num: i16,
    pub min_version: i16,
    pub max_version: i16,
}

impl KafkaApi {
    fn new(name: &'static str, key_num: i16, min_version: i16, max_version: i16) -> Self {
        Self {
            name,
            key_num,
            min_version,
            max_version,
        }
    }
}

pub static CAPABILITIES: LazyLock<Vec<KafkaApi>> = LazyLock::new(|| {
    vec![
        KafkaApi::new("Produce", 0, 0, 11),
        KafkaApi::new("Fetch", 1, 0, 16),
        KafkaApi::new("ApiVersions", 18, 0, 4),
        KafkaApi::new("DescribeTopicPartitions", 75, 0, 0),
    ]
});
