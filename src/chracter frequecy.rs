use std::collections::BTreeMap;

/// Count the frequency of each character and return
/// the result sorted by character.
///
/// Example:
/// Input: "banana"
/// Output:
/// [('a', 3), ('b', 1), ('n', 2)]

pub fn char_frequency(input: &str) -> Vec<(char, usize)> {
    let mut map = BTreeMap::new();

    // Count frequency of each character
    for ch in input.chars() {
        *map.entry(ch).or_insert(0) += 1;
    }

    // Convert the map into a vector
    map.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty() {
        let result: Vec<(char, usize)> = Vec::new();
        assert_eq!(char_frequency(""), result);
    }

    #[test]
    fn test_single_character() {
        assert_eq!(char_frequency("a"), vec![('a', 1)]);
    }

    #[test]
    fn test_banana() {
        assert_eq!(
            char_frequency("banana"),
            vec![
                ('a', 3),
                ('b', 1),
                ('n', 2),
            ]
        );
    }

    #[test]
    fn test_abcabc() {
        assert_eq!(
            char_frequency("abcabc"),
            vec![
                ('a', 2),
                ('b', 2),
                ('c', 2),
            ]
        );
    }

    #[test]
    fn test_numbers() {
        assert_eq!(
            char_frequency("112233"),
            vec![
                ('1', 2),
                ('2', 2),
                ('3', 2),
            ]
        );
    }
}