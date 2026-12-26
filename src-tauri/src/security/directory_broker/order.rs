//! Lossless UTF-16 storage helpers for the disk-backed manifest.

pub fn encode_utf16_le(component: &[u16]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(component.len() * 2);
    for unit in component { bytes.extend_from_slice(&unit.to_le_bytes()); }
    bytes
}

pub fn decode_utf16_le(bytes: &[u8]) -> Result<Vec<u16>, &'static str> {
    if bytes.len() % 2 != 0 { return Err("UTF-16 byte length is not even"); }
    Ok(bytes.chunks_exact(2).map(|pair| u16::from_le_bytes([pair[0], pair[1]])).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf16_storage_roundtrips_surrogate_pairs_and_unpaired_units() {
        let value = vec![0x0041, 0xD83D, 0xDE80, 0xD800];
        assert_eq!(decode_utf16_le(&encode_utf16_le(&value)).unwrap(), value);
    }


}
