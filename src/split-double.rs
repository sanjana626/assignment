/// Split a mutable slice into two disjoint mutable slices
/// and double the values in each half.
///
/// Example:
/// Input : [1, 2, 3, 4]
/// Output: [2, 4, 6, 8]

pub fn split_and_double(numbers: &mut [i32]) {
    // Split the slice into two mutable halves
    let mid = numbers.len() / 2;
    let (left, right) = numbers.split_at_mut(mid);

    // Double elements in the left half
    for value in left.iter_mut() {
        *value *= 2;
    }

    // Double elements in the right half
    for value in right.iter_mut() {
        *value *= 2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty() {
        let mut nums = [];
        split_and_double(&mut nums);
        assert_eq!(nums, []);
    }

    #[test]
    fn test_even_length() {
        let mut nums = [1, 2, 3, 4];
        split_and_double(&mut nums);
        assert_eq!(nums, [2, 4, 6, 8]);
    }

    #[test]
    fn test_odd_length() {
        let mut nums = [1, 2, 3, 4, 5];
        split_and_double(&mut nums);
        assert_eq!(nums, [2, 4, 6, 8, 10]);
    }

    #[test]
    fn test_single_element() {
        let mut nums = [7];
        split_and_double(&mut nums);
        assert_eq!(nums, [14]);
    }

    #[test]
    fn test_negative_numbers() {
        let mut nums = [-1, -2, -3, -4];
        split_and_double(&mut nums);
        assert_eq!(nums, [-2, -4, -6, -8]);
    }
}