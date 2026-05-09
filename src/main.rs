use clap::Parser;
use std::fs;

mod remainder_ff;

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
    ///
    /// - message: dividend
    /// - divisor: fixed (in our case unknown, the goal is to find it)
    /// - checksum: remainder
    ///
    /// we can get a complete division without a remainder by subtracting the remainder from the dividend first
    fn as_divisible_polynomial(&mut self) -> &mut [u8] {
        let unchanged = self.message.len() - self.checksum.len();
        for i in unchanged..self.message.len() {
            self.message[i] ^= self.checksum[i - unchanged];
        }
        self.message
    }
}

// fn find_ff_poly_gcd<'a>(poly1: &[u8], poly2: &[u8]) -> Vec<u8> {
//     todo!()
// }

fn get_binary_from_code(line: &str) -> Option<Vec<u8>> {
    let base32_code = line.trim();
    base32::decode(base32::Alphabet::Rfc4648 { padding: false }, base32_code)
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
            CrcPair::from_checksum_length(&mut code, width).as_divisible_polynomial(),
        );
    }
}
