/*
  3983. Subsequence After One Replacement
  
  You are given two strings s and t consisting of lowercase English letters.
  You may choose at most one index in s and replace the character at that index with any lowercase English letter.
  
  Return true if it is possible to make s a subsequence of t; otherwise, return false.
  
  Example 1:
  Input: s = "cat", t = "chat"
  Output: true
  Explanation:
      Replace s[1] from 'a' to 'h'. The resulting string is "cht".
      "cht" is a subsequence of "chat" because we can match 'c', 'h', and 't' in order.
  
  Example 2:
  Input: s = "plane", t = "apple"
  Output: false
  Explanation:
      The characters 'p', 'l', and 'e' can be matched in t, but the remaining characters cannot be matched while preserving the required order.
      Even after replacing any one character in s, it is impossible to make s a subsequence of t.
*/
impl Solution {
    pub fn can_make_subsequence(s: String, t: String) -> bool {
        let pattern = s.as_bytes();
        let m = pattern.len();
        if m > t.len() {
            return false;
        }

        let (mut exact, mut flex) = (0, 0);

        for c in t.bytes() {
            let old_exact = exact;

            if pattern[exact] == c {
                exact += 1;
            }
            if pattern[flex] == c {
                flex += 1;
            }
            
            flex = flex.max(old_exact + 1);

            if flex == m {
                return true;
            }
        }

        false
    }
}
