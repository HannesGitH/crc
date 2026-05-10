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
}

fn get_binary_from_code(line: &str) -> Option<Vec<u8>> {
    let base32_code = line.trim();
    base32::decode(base32::Alphabet::Rfc4648 { padding: false }, base32_code)
}

fn main() -> Result<(), String> {
    let args = Args::parse();
    let mut binary_codes: Vec<Vec<u8>> = fs::read_to_string(&args.file)
        .unwrap()
        .lines()
        .filter_map(get_binary_from_code)
        .collect();
    if binary_codes.len() < 2 {
        return Err("need at least 2 codes to find a common divisor".to_string());
    }

    let mut gcd = binary_codes[0].clone();
    for code in &mut binary_codes[1..] {
        gcd = ff::gcd(&gcd, code);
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
