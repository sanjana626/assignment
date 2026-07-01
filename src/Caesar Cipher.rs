/// Caesar Cipher using a constant alphabet.
///
/// Each letter is shifted by the given amount.
/// Non-alphabetic characters remain unchanged.

const ALPHABET: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";

pub fn caesar_cipher(input: &str, shift: usize) -> String {
    let mut result = String::new();

    let shift = shift % 26;

    for ch in input.chars() {
        if ch.is_ascii_alphabetic() {
            let is_lowercase = ch.is_ascii_lowercase();

            let upper = ch.to_ascii_uppercase();

            let index = ALPHABET.find(upper).unwrap();

            let new_index = (index + shift) % 26;

            let mut new_char = ALPHABET.chars().nth(new_index).unwrap();

            if is_lowercase {
                new_char = new_char.to_ascii_lowercase();
            }

            result.push(new_char);
        } else {
            // Leave spaces, numbers and symbols unchanged
            result.push(ch);
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shift_one() {
        assert_eq!(caesar_cipher("ABC", 1), "BCD");
    }

    #[test]
    fn test_shift_three() {
        assert_eq!(caesar_cipher("XYZ", 3), "ABC");
    }

    #[test]
    fn test_lowercase() {
        assert_eq!(caesar_cipher("rust", 2), "twuv");
    }

    #[test]
    fn test_sentence() {
        assert_eq!(
            caesar_cipher("Hello World!", 3),
            "Khoor Zruog!"
        );
    }

    #[test]
    fn test_zero_shift() {
        assert_eq!(caesar_cipher("Rust", 0), "Rust");
    }

    #[test]
    fn test_large_shift() {
        assert_eq!(caesar_cipher("ABC", 29), "DEF");
    }
}