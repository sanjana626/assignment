use std::collections::HashMap;

/// Groups words that are anagrams of each other.
///
/// Example:
/// Input:
/// ["eat", "tea", "tan", "ate", "nat", "bat"]
///
/// Output:
/// [
///   ["eat", "tea", "ate"],
///   ["tan", "nat"],
///   ["bat"]
/// ]
pub fn group_anagrams(words: Vec<String>) -> Vec<Vec<String>> {
    let mut map: HashMap<String, Vec<String>> = HashMap::new();

    for word in words {
        // Create a sorted version of the word
        let mut chars: Vec<char> = word.chars().collect();
        chars.sort();

        let key: String = chars.into_iter().collect();

        map.entry(key)
            .or_insert_with(Vec::new)
            .push(word);
    }

    map.into_values().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty() {
        let words: Vec<String> = Vec::new();
        let result = group_anagrams(words);
        assert!(result.is_empty());
    }

    #[test]
    fn test_single_word() {
        let words = vec!["rust".to_string()];
        let result = group_anagrams(words);

        assert_eq!(result.len(), 1);
        assert_eq!(result[0], vec!["rust"]);
    }

    #[test]
    fn test_group_anagrams() {
        let words = vec![
            "eat".to_string(),
            "tea".to_string(),
            "tan".to_string(),
            "ate".to_string(),
            "nat".to_string(),
            "bat".to_string(),
        ];

        let result = group_anagrams(words);

        // We expect 3 groups
        assert_eq!(result.len(), 3);
    }

    #[test]
    fn test_no_anagrams() {
        let words = vec![
            "dog".to_string(),
            "cat".to_string(),
            "bird".to_string(),
        ];

        let result = group_anagrams(words);

        assert_eq!(result.len(), 3);
    }

    #[test]
    fn test_all_same() {
        let words = vec![
            "abc".to_string(),
            "bca".to_string(),
            "cab".to_string(),
        ];

        let result = group_anagrams(words);

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].len(), 3);
    }
}