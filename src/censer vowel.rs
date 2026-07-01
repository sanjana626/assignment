/// Replaces every vowel in the string with '*'.
///
/// Example:
/// Input : "Rust Programming"
/// Output: "R*st Pr*gr*mm*ng"

pub fn censor_vowels(text: &mut String) {
    let mut result = String::new();

    for ch in text.chars() {
        match ch {
            'a' | 'e' | 'i' | 'o' | 'u'
            | 'A' | 'E' | 'I' | 'O' | 'U' => result.push('*'),
            _ => result.push(ch),
        }
    }

    *text = result;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_string() {
        let mut s = String::from("");
        censor_vowels(&mut s);
        assert_eq!(s, "");
    }

    #[test]
    fn test_lowercase_vowels() {
        let mut s = String::from("hello");
        censor_vowels(&mut s);
        assert_eq!(s, "h*ll*");
    }

    #[test]
    fn test_uppercase_vowels() {
        let mut s = String::from("AEIOU");
        censor_vowels(&mut s);
        assert_eq!(s, "*****");
    }

    #[test]
    fn test_mixed_string() {
        let mut s = String::from("Rust Programming");
        censor_vowels(&mut s);
        assert_eq!(s, "R*st Pr*gr*mm*ng");
    }

    #[test]
    fn test_no_vowels() {
        let mut s = String::from("rhythm");
        censor_vowels(&mut s);
        assert_eq!(s, "rhythm");
    }
}