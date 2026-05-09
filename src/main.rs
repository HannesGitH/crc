use base32;
use clap::{Parser, builder::PossibleValuesParser};
use std::fs;

/// Reverse engineers what algorithm might have been used to generate a code
/// s.t. we can use the same to generate more of them
#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    /// expected width of the checksum in bits
    #[arg(short, long)]
    width: Option<usize>,

    /// file containing base32 codes
    #[arg(short, long)]
    file: String,
}

#[derive(Debug)]
struct CrcPair<'a> {
    message: &'a mut [u8],
    // first byte must not be zero
    checksum: &'a [u8],
}

impl CrcPair<'_> {
    fn from_checksum_length<'a>(bytes: &'a mut [u8], checksum_length: usize) -> CrcPair<'a> {
        // TODO: allow non-byte checksum_lengths
        let (message, checksum) = bytes.split_at_mut(bytes.len() - (checksum_length >> 3));
        assert!(checksum[0] != 0);
        CrcPair { message, checksum }
    }

    /// as crc is polynomial division with
    /// - message: dividend
    /// - divisor: fixed (in our case unknown, the goal is to find it)
    /// - checksum: remainder
    /// we can get a complete division without a remainder by subtracting the remainder from the dividend first
    fn to_divisible_polynomial(&mut self) -> &mut [u8] {
        let unchanged = self.message.len() - self.checksum.len();
        for i in unchanged..self.message.len() {
            self.message[i] ^= self.checksum[i - unchanged];
        }
        self.message
    }
}

fn rem_ff_poly<'a>(dividend: &'a [u8], divisor: &[u8]) -> Vec<u8> {
    assert!(
        divisor[0] & 0x80 != 0,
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
    let mut remainder: Vec<u8> = Vec::with_capacity(remainder_len);
    for dividend_bit_pos in 0..dividend.len() * 8 {
        // shift remainder register
        for idx in 0..remainder_len - 1 {
            // shift each byte in the remainder register to the left, and append most significant bit from the next byte
            remainder[idx] = remainder[idx] << 1 | (remainder[idx + 1] >> 7);
        }
        // append the most significant bit from the dividend to the remainder
        let next_bit = (dividend[dividend_bit_pos / 8] >> (7 - dividend_bit_pos % 8)) & 1;
        remainder[remainder_len - 1] = remainder[remainder_len - 1] << 1 | next_bit;
        // the first bit of our register is not 1, so we continue shifting (until this condition is met)
        if (remainder[0] & (0x80 >> dividend_bit_pos)) == 0 {
            continue;
        }
        // xor the whole register with the divisor
        for idx in 0..remainder.len() {
            remainder[idx] = remainder[idx] ^ divisor[idx];
        }
    }
    remainder
}

fn find_ff_poly_gcd<'a>(poly1: &[u8], poly2: &[u8]) -> Vec<u8> {}

fn get_binary_from_code(line: &str) -> Option<Vec<u8>> {
    let base32_code = line.trim();
    let binary_code = base32::decode(base32::Alphabet::Rfc4648 { padding: false }, base32_code);
    binary_code
}

fn main() {
    let args = Args::parse();
    let width = args.width.unwrap_or(8);
    let binary_codes: Vec<Vec<u8>> = fs::read_to_string(&args.file)
        .unwrap()
        .lines()
        .filter_map(get_binary_from_code)
        .collect();
    for mut code in binary_codes {
        println!(
            "divisible part: {:?}",
            CrcPair::from_checksum_length(&mut code, width).to_divisible_polynomial(),
        );
    }
}
