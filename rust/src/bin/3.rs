struct Solution;

impl Solution {
  pub fn length_of_longest_substring(s: String) -> i32 {
    use std::collections::HashSet;

    // No abnormal chars so as_bytes is perfectly fine here
    // HashSet<u8> is smaller and faster than HashSet<char>
    // No extra allocations or conversions
    let s = s.as_bytes();
    let mut set = HashSet::new();
    let mut left = 0;
    let mut right = 0;

    let mut max_len = 0;

    // We dont use i32 for right/left because Rust indexing expects usize so
    // s[right] and s[left] would throw errors
    while right < s.len() {
      if !set.contains(&s[right]) {
        set.insert(&s[right]);
        // Therefore, we cast i32 here
        max_len = max_len.max((right - left + 1) as i32);
        right += 1;
      } else {
        set.remove(&s[left]);
        left += 1;
      }
    }

    max_len
  }
}

fn main() {
  let tests = [
    ("abcabcbb", 3),
    ("bbbbb", 1),
    ("pwwkew", 3),
    ("", 0),
    ("a", 1),
    ("abcdefg", 7),
    ("dvdf", 3),
  ];
  for (s, expected) in &tests {
    let result = Solution::length_of_longest_substring(s.to_string());
    println!("Input: \"{}\", Output: {}, Expected: {}", s, result, expected);
    assert_eq!(result, *expected);
  }
}
