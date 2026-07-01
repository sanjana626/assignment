/// Reverse the order of words in a sentence.
///
/// Example:
/// Input:  "Rust is awesome"
/// Output: "awesome is Rust"

pub fn reverse_words(input: &str) -> String {
    let words: Vec<&str> = input.split_whitespace().collect();

    let mut result = String::new();

    for (i, word) in words.iter().rev().enumerate() {
        if i > 0 {
            result.push(' ');
        }
        result.push_str(word);
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty() {
        assert_eq!(reverse_words(""), "");
    }

    #[test]
    fn test_single_word() {
        assert_eq!(reverse_words("Rust"), "Rust");
    }

    #[test]
    fn test_multiple_words() {
        assert_eq!(
            reverse_words("Rust is awesome"),
            "awesome is Rust"
        );
    }

    #[test]
    fn test_extra_spaces() {
        assert_eq!(
            reverse_words("  Hello   Rust   World  "),
            "World Rust Hello"
        );
    }

    #[test]
    fn test_two_words() {
        assert_eq!(
            reverse_words("Hello World"),
            "World Hello"
        );
    }
}