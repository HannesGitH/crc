use clap::Parser;
use std::fs;

mod ff;

/// Reverse engineers what algorithm might have been used to generate a code
/// s.t. we can use the same to generate more of them
#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    /// file containing base32 codes
    #[arg(short, long)]
    file: String,

    /// whether to check against additional xor-ing
    #[arg(short, long)]
    check_xor: bool,
}

fn get_binary_from_code(line: &str) -> Option<Vec<u8>> {
    let base32_code = line.trim();
    base32::decode(base32::Alphabet::Rfc4648 { padding: false }, base32_code)
}

fn xor_byte_stream(code1: &[u8], code2: &[u8]) -> Result<Vec<u8>, String> {
    if code1.len() != code2.len() {
        return Err("when trying XOR all codes must have the same length".to_string());
    }
    let mut xored = Vec::new();
    for (b1, b2) in code1.iter().zip(code2.iter()) {
        xored.push(b1 ^ b2);
    }
    Ok(xored)
}

fn main() -> Result<(), String> {
    let args = Args::parse();
    let binary_codes: Vec<Vec<u8>> = fs::read_to_string(&args.file)
        .unwrap()
        .lines()
        .filter_map(get_binary_from_code)
        .collect();

    let min_codes = if args.check_xor { 3 } else { 2 };

    if binary_codes.len() < min_codes {
        return Err(format!(
            "need at least {} codes to find a common divisor",
            min_codes
        ));
    }

    let xor_undo_code = &binary_codes[0];

    let checked_xor = |code: &[u8]| {
        if args.check_xor {
            xor_byte_stream(code, xor_undo_code)
        } else {
            Ok(code.to_vec())
        }
    };

    let mut gcd = checked_xor(&binary_codes[1])?;
    for code in &binary_codes[(min_codes - 1)..] {
        gcd = ff::gcd(&gcd, &checked_xor(code)?);
        if gcd.is_empty() {
            return Err("no common divisor found".to_string());
        }
    }

    if gcd.len() == 1 && gcd[0] == 1u8 {
        return Err("codes are coprime, seemingly not crc".to_string());
    }

    println!("{:?}", gcd);
    Ok(())
}
