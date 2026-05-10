use super::remainder::rem_ff_poly;

#[allow(dead_code)]
pub fn gcd_ff_poly(poly1: &[u8], poly2: &[u8]) -> Vec<u8> {
    let p1_vec = poly1.to_vec();
    let p2_vec = poly2.to_vec();

    let (mut larger, mut smaller): (Vec<u8>, Vec<u8>) = if poly1.len() > poly2.len() {
        (p1_vec, p2_vec)
    } else if poly1.len() < poly2.len() {
        (p2_vec, p1_vec)
    } else if poly1[0] > poly2[0] {
        (p1_vec, p2_vec)
    } else if poly1[0] < poly2[0] {
        (p2_vec, p1_vec)
    } else {
        return p1_vec;
    };

    loop {
        let remainder = rem_ff_poly(&larger, &smaller);
        (larger, smaller) = (smaller, remainder);
        if smaller.is_empty() {
            return larger.to_vec();
        }
    }
}

#[cfg(test)]
mod tests {
    // Note this useful idiom: importing names from outer (for mod tests) scope.
    use super::*;

    #[test]
    fn test_gcd_ff_poly_trivial() {
        assert_eq!(gcd_ff_poly(&[0b11], &[0b11]), vec![0b11]);
    }

    #[test]
    fn test_gcd_ff_poly_exact_multiple() {
        assert_eq!(gcd_ff_poly(&[0b110], &[0b1100]), vec![0b110]);
        assert_eq!(
            gcd_ff_poly(&[0b110, 0b10000000], &[0b1101, 0b00000000]),
            vec![0b110, 0b10000000]
        );
    }

    #[test]
    fn test_gcd_ff_poly_normal_single_byte() {
        assert_eq!(gcd_ff_poly(&[0b1001], &[0b110001]), vec![0b111]);
        assert_eq!(gcd_ff_poly(&[0b11101], &[0b10111]), vec![0b11]);
        assert_eq!(gcd_ff_poly(&[0b100011], &[0b1111001]), vec![0b111]);
    }

    #[test]
    fn test_gcd_ff_poly_normal_multi_byte() {
        // Building blocks (all irreducible in GF(2)[x]):
        //   A = x^8 + x^4 + x^3 + x + 1   (the AES polynomial, 0x11b)
        //   B = x^4 + x + 1                (0x13)
        //   C = x^3 + x + 1                (0x0b)
        //   Q = x^7 + x + 1                (0x83)
        //
        // Since A, B, C, Q are pairwise coprime irreducibles, the gcd of any
        // two products is the product of the irreducibles they share.

        // gcd(A*B, A*C) = A
        //   A*B = 0x129d (deg 12)
        //   A*C = 0x0bf5 (deg 11)
        //   A   = 0x011b (deg 8)
        assert_eq!(gcd_ff_poly(&[0x12, 0x9d], &[0x0b, 0xf5]), vec![0x01, 0x1b]);

        // gcd(A*B*C, A*B*Q) = A*B
        //   A*B*C = 0xa34f         (deg 15, 2 bytes)
        //   A*B*Q = 0x09_7927      (deg 19, 3 bytes)
        //   A*B   = 0x129d         (deg 12, 2 bytes)
        assert_eq!(
            gcd_ff_poly(&[0xa3, 0x4f], &[0x09, 0x79, 0x27]),
            vec![0x12, 0x9d]
        );

        // gcd(A^2 * B, A^2 * C) = A^2
        //   A^2 * B = 0x13_179f    (deg 20, 3 bytes)
        //   A^2 * C = 0x0b_09e7    (deg 19, 3 bytes)
        //   A^2     = 0x01_0145    (deg 16, 3 bytes)
        assert_eq!(
            gcd_ff_poly(&[0x13, 0x17, 0x9f], &[0x0b, 0x09, 0xe7]),
            vec![0x01, 0x01, 0x45]
        );
    }
}
