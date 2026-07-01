/// Find the minimum and maximum values in a slice
/// without using iterator helper methods like
/// min(), max(), iter().min(), or iter().max().
///
/// Returns None if the slice is empty.

pub fn min_max(numbers: &[i32]) -> Option<(i32, i32)> {
    if numbers.is_empty() {
        return None;
    }

    let mut min = numbers[0];
    let mut max = numbers[0];

    // Start from the second element
    for i in 1..numbers.len() {
        if numbers[i] < min {
            min = numbers[i];
        }

        if numbers[i] > max {
            max = numbers[i];
        }
    }

    Some((min, max))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty() {
        assert_eq!(min_max(&[]), None);
    }

    #[test]
    fn test_single_element() {
        assert_eq!(min_max(&[10]), Some((10, 10)));
    }

    #[test]
    fn test_positive_numbers() {
        assert_eq!(min_max(&[3, 8, 1, 6, 9, 2]), Some((1, 9)));
    }

    #[test]
    fn test_negative_numbers() {
        assert_eq!(min_max(&[-5, -2, -9, -1]), Some((-9, -1)));
    }

    #[test]
    fn test_mixed_numbers() {
        assert_eq!(min_max(&[-3, 0, 7, -8, 4]), Some((-8, 7)));
    }

    #[test]
    fn test_duplicate_values() {
        assert_eq!(min_max(&[5, 5, 5, 5]), Some((5, 5)));
    }
}