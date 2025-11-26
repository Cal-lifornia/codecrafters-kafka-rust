use kafka_macro::KwpRead;

use crate::kwp::kwp_type::NullableString;

#[derive(Debug, KwpRead)]
pub struct KwpRequestHeaderV2 {
    pub api_key: i16,
    pub api_version: i16,
    pub correlation_id: i32,
    pub client_id: NullableString,
    pub tag_buffer: u8,
}

// impl KwpRead for KwpRequestHeaderV2 {
//     fn parse(input: &mut &[u8]) -> std::io::Result<Self> {
//         Ok(Self {
//             api_key: KwpRead::parse(input)?,
//             api_version: KwpRead::parse(input)?,
//             correlation_id: KwpRead::parse(input)?,
//             client_id: KwpRead::parse(input)?,
//             tag_buffer: KwpRead::parse(input)?,
//         })
//     }
// }
