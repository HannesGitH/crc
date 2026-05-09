fn bit_at(array: &[u8], pos: usize) -> bool {
    (array[pos / 8] >> (7 - pos % 8)) & 1 != 0
}

#[allow(dead_code)]
fn rem_ff_poly(dividend: &[u8], divisor: &[u8]) -> Vec<u8> {
    // figure out where our divisor starts (where the first non-zero bit is located)
    let mut divisor_degree = 0;
    while !bit_at(divisor, divisor_degree) {
        divisor_degree += 1;
    }
    // we always want the first bit to be exactly 1 outside the register, so we can use the carry to decide
    divisor_degree += 1;

    // if we had a bunch of leading zeros, we can discard them
    let bytes_to_discard = divisor_degree / 8;
    let bits_to_discard = divisor_degree % 8;

    let remainder_len = divisor.len() - bytes_to_discard;
    let mut remainder: Vec<u8> = vec![0; remainder_len];

    let mut shifted_divisor = vec![0; remainder_len];
    for idx in 0..remainder_len {
        shifted_divisor[idx] = divisor[idx + bytes_to_discard] << bits_to_discard
            | if idx < remainder_len - 1 {
                divisor[idx + bytes_to_discard + 1] << (8 - bits_to_discard)
            } else {
                0
            };
    }

    for dividend_bit_pos in 0..dividend.len() * 8 {
        // shift remainder register
        // and append the most significant bit from the dividend to the remainder
        let mut carry: u8 = bit_at(dividend, dividend_bit_pos).into();
        for idx in (0..remainder_len).rev() {
            // shift each byte in the remainder register to the left, and append most significant bit from the next byte
            let next_carry = remainder[idx] >> 7;
            remainder[idx] = (remainder[idx] << 1) | carry;
            carry = next_carry;
        }
        if bits_to_discard != 0 {
            carry = remainder[0] >> (bits_to_discard - 1);
        }
        if carry == 1 {
            // xor the whole register with the divisor
            for idx in 0..remainder.len() {
                remainder[idx] ^= shifted_divisor[idx];
            }
        }
    }
    if bits_to_discard != 0 {
        remainder[0] &= (1 << bits_to_discard) - 1;
    }
    remainder
}

#[cfg(test)]
mod tests {
    // Note this useful idiom: importing names from outer (for mod tests) scope.
    use super::*;

    #[test]
    fn test_remainder_ff_byte_aligned() {
        assert_eq!(
            rem_ff_poly(&[0b11000010, 0b00000000], &[0b00000001, 0b00011101]),
            [0b00001111]
        );
        assert_eq!(
            rem_ff_poly(&[0x31, 0x32, 0x33, 0x34, 0x00], &[0x01, 0x0F]),
            [0x03]
        );
    }

    #[test]
    fn test_remainder_ff_non_byte_aligned_single_byte() {
        assert_eq!(rem_ff_poly(&[0b10010], &[0b11]), [0b0]);
        assert_eq!(
            rem_ff_poly(&[0b1001, 0b01001010, 0b01010010], &[0b110101]),
            [0b10010]
        );
    }
    #[test]
    fn test_remainder_ff_non_byte_aligned_multi_byte() {
        assert_eq!(
            rem_ff_poly(&[0b1001, 0b01001010, 0b01010010], &[0b1101, 0b01110101]),
            [0b111, 0b01110000]
        );
    }
}
