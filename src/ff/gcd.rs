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
    fn test_gcd_ff_poly_normal() {}
}
