/// Returns the longest word from the given string.
///
/// If multiple words have the same maximum length,
/// the first one is returned.
///
/// Example:
/// "Rust is amazing"
/// returns "amazing"

pub fn longest_word(input: &str) -> &str {
    let mut longest = "";

    for word in input.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }

    longest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty() {
        assert_eq!(longest_word(""), "");
    }

    #[test]
    fn test_single_word() {
        assert_eq!(longest_word("Rust"), "Rust");
    }

    #[test]
    fn test_multiple_words() {
        assert_eq!(longest_word("Rust is amazing"), "amazing");
    }

    #[test]
    fn test_first_longest() {
        assert_eq!(longest_word("apple banana mango"), "banana");
    }

    #[test]
    fn test_spaces() {
        assert_eq!(longest_word("   hello   world   "), "hello");
    }
}