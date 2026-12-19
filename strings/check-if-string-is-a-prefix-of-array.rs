/*
  1961. Check If String Is a Prefix of Array
  
  Given a string s and an array of strings words, determine whether s is a prefix string of words.
  A string s is a prefix string of words if s can be made by concatenating the first k strings in words for some positive k no larger than words.length.
  
  Return true if s is a prefix string of words, or false otherwise.
   
  Example 1:
  Input: s = "iloveleetcode", words = ["i","love","leetcode","apples"]
  Output: true
  Explanation:
  s can be made by concatenating "i", "love", and "leetcode" together.
  
  Example 2:
  Input: s = "iloveleetcode", words = ["apples","i","love","leetcode"]
  Output: false
  Explanation:
  It is impossible to make s using a prefix of arr.
*/
impl Solution {
    pub fn is_prefix_string(s: String, words: Vec<String>) -> bool {
        let mut remaining = s.as_str();

        for word in &words {
            let Some(rest) = remaining.strip_prefix(word.as_str()) else {
                return false;
            };

            remaining = rest;
            if remaining.is_empty() {
                return true;
            }
        }

        false
    }
}
