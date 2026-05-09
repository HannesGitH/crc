#[allow(dead_code)]
fn rem_ff_poly(dividend: &[u8], divisor: &[u8]) -> Vec<u8> {
    assert!(
        divisor[0] != 0,
        "divisor must not have its first byte be zero"
    );
    // figure out where our divisor starts (where the first non-zero bit is located)
    let mut first_byte_offset = 0;
    while (divisor[0] << first_byte_offset) & 0x80 == 0 {
        first_byte_offset += 1;
    }
    // 8 bits in each u8
    let divisor_degree = divisor.len() * 8 - first_byte_offset;
    // the remainder is always exactly one bit shorter than the divisor
    let remainder_len = divisor.len() - if first_byte_offset == 7 { 1 } else { 0 };
    let mut remainder: Vec<u8> = vec![0; remainder_len];
    for dividend_bit_pos in 0..dividend.len() * 8 - divisor_degree {
        // shift remainder register
        for idx in 0..remainder_len - 1 {
            // shift each byte in the remainder register to the left, and append most significant bit from the next byte
            remainder[idx] = remainder[idx] << 1 | (remainder[idx + 1] >> 7);
        }
        // append the most significant bit from the dividend to the remainder
        let next_bit = (dividend[dividend_bit_pos / 8] >> (7 - dividend_bit_pos % 8)) & 1;
        remainder[remainder_len - 1] = remainder[remainder_len - 1] << 1 | next_bit;
        // the first bit of our register is not 1, so we continue shifting (until this condition is met)
        if (remainder[dividend_bit_pos / 8] & (0x80 >> (dividend_bit_pos % 8))) == 0 {
            continue;
        }
        // xor the whole register with the divisor
        for idx in 0..remainder.len() {
            remainder[idx] ^= divisor[idx];
        }
    }
    remainder
}

#[cfg(test)]
mod tests {
    // Note this useful idiom: importing names from outer (for mod tests) scope.
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(
            rem_ff_poly(&[0b11000010, 0b00000000], &[0b00000001, 0b00011101]),
            [0b00001111]
        );
    }
}
