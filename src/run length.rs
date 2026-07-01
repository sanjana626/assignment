/// Run-Length Encoding
///
/// Example:
/// "aaabbc" -> "3a2b1c"
/// "abcd"   -> "1a1b1c1d"

pub fn run_length_encode(input: &str) -> String {
    // Return empty string if input is empty
    if input.is_empty() {
        return String::new();
    }

    let mut result = String::new();
    let mut chars = input.chars();

    // Take the first character
    let mut current = chars.next().unwrap();
    let mut count = 1;

    // Process remaining characters
    for ch in chars {
        if ch == current {
            count += 1;
        } else {
            result.push_str(&count.to_string());
            result.push(current);

            current = ch;
            count = 1;
        }
    }

    // Store the last sequence
    result.push_str(&count.to_string());
    result.push(current);

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty() {
        assert_eq!(run_length_encode(""), "");
    }

    #[test]
    fn test_single_char() {
        assert_eq!(run_length_encode("a"), "1a");
    }

    #[test]
    fn test_same_chars() {
        assert_eq!(run_length_encode("aaaa"), "4a");
    }

    #[test]
    fn test_mixed_chars() {
        assert_eq!(run_length_encode("aaabbc"), "3a2b1c");
    }

    #[test]
    fn test_no_repetition() {
        assert_eq!(run_length_encode("abcd"), "1a1b1c1d");
    }

    #[test]
    fn test_long_sequence() {
        assert_eq!(run_length_encode("aaaabbbccdaa"), "4a3b2c1d2a");
    }
}