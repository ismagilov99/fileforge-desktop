//! JSON-safe numeric serialization for JavaScript IPC.
//!
//! JavaScript `number` cannot exactly represent every `u64`/`i64`; serialize byte
//! counts, counters and pagination identifiers as decimal strings to avoid rounding.
use serde::Serializer;

pub fn u64_as_decimal<S>(value: &u64, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serializer.serialize_str(&value.to_string())
}

pub fn option_u64_as_decimal<S>(value: &Option<u64>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    match value {
        Some(value) => serializer.serialize_some(&value.to_string()),
        None => serializer.serialize_none(),
    }
}
