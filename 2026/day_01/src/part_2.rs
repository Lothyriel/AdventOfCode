use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

pub fn dusty_shed(input: &str) -> usize {
    let ids = input.lines().filter_map(|n| n.parse::<usize>().ok());

    let freq = ids.fold(HashMap::new(), |mut acc, n| {
        *acc.entry(n).or_insert(0) += 1;
        acc
    });

    let mut top_k: BinaryHeap<_> = freq
        .iter()
        .map(|(&key, &count)| (Reverse(count), key))
        .collect();

    std::iter::from_fn(|| top_k.pop())
        .take(3)
        .map(|(_, n)| n)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let input = r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"#;

        let result = dusty_shed(input);
        assert_eq!(193050, result);
    }

    #[test]
    fn input() {
        let input = include_str!("input");
        let result = dusty_shed(input);
        assert_eq!(0, result);
    }
}
