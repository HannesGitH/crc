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
    let byte_discarded = if first_byte_offset == 7 { 1 } else { 0 };
    let remainder_len = divisor.len() - byte_discarded;
    let mut remainder: Vec<u8> = vec![0; remainder_len];
    for dividend_bit_pos in 0..dividend.len() * 8
    // - divisor_degree
    {
        // shift remainder register
        // and append the most significant bit from the dividend to the remainder
        let mut carry = (dividend[dividend_bit_pos / 8] >> (7 - dividend_bit_pos % 8)) & 1;
        for idx in (0..remainder_len).rev() {
            // shift each byte in the remainder register to the left, and append most significant bit from the next byte
            let next_carry = remainder[idx] >> 7;
            remainder[idx] = (remainder[idx] << 1) | carry;
            carry = next_carry;
        }
        if carry == 1 {
            // xor the whole register with the divisor
            for idx in 0..remainder.len() {
                remainder[idx] ^= divisor[idx + byte_discarded];
            }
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
