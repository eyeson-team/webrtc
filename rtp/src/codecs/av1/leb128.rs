use bytes::{BufMut, Bytes, BytesMut};

pub fn encode_leb128(mut val: u32) -> u32 {
    let mut b = 0;
    loop {
        b |= val & 0b_0111_1111;
        val >>= 7;
        if val != 0 {
            b |= 0b_1000_0000;
            b <<= 8;
        } else {
            return b;
        }
    }
}

pub fn decode_leb128(mut val: u64) -> u32 {
    let mut b = 0;
    loop {
        b |= val & 0b_0111_1111;
        val >>= 8;
        if val == 0 {
            return b as u32;
        }
        b <<= 7;
    }
}

pub fn read_leb128(bytes: &Bytes) -> (u32, usize) {
    let mut result = 0u32;
    let mut shift = 0;
    for i in 0..bytes.len() {
        let byte = bytes[i];
        result |= ((byte & 0b_0111_1111) as u32) << shift;
        if byte & 0b_1000_0000 == 0 {
            return (result, i + 1);
        }
        shift += 7;
    }
    (0, 0)
}

pub fn leb128_size(value: u32) -> usize {
    let mut size = 0;
    let mut value = value;
    while value >= 0b_1000_0000 {
        size += 1;
        value >>= 7;
    }
    size + 1
}

pub trait BytesMutExt {
    fn put_leb128(&mut self, n: u32);
}

impl BytesMutExt for BytesMut {
    fn put_leb128(&mut self, n: u32) {
        let mut value = n;
        loop {
            let mut byte = (value & 0b_0111_1111) as u8;
            value >>= 7;
            if value != 0 {
                byte |= 0b_1000_0000;
            }
            self.put_u8(byte);
            if value == 0 {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_round_trip_with_read_leb128() {
        let test_values = [
            0,
            1,
            127,
            128,
            300,
            16383,
            16384,
            2097151,
            268435456,
            268435455,
            u32::MAX,
        ];

        for &original_value in &test_values {
            let mut buf = BytesMut::new();
            buf.put_leb128(original_value);

            let bytes = buf.freeze();
            let (decoded_value, bytes_read) = read_leb128(&bytes);

            assert_eq!(
                original_value, decoded_value,
                "Round trip failed for value {}",
                original_value
            );
            assert_eq!(
                bytes_read,
                bytes.len(),
                "Bytes read mismatch for value {}: expected={}, actual={}",
                original_value,
                bytes.len(),
                bytes_read
            );
        }
    }
}
