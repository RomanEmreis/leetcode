/*
  3884. First Matching Character From Both Ends
  
  You are given a string s of length n consisting of lowercase English letters.
  
  Return the smallest index i such that s[i] == s[n - i - 1].
  
  If no such index exists, return -1.
  
  Example 1:
  Input: s = "abcacbd"
  Output: 1
  Explanation:
  At index i = 1, s[1] and s[5] are both 'b'.
  No smaller index satisfies the condition, so the answer is 1.
  
  Example 2:
  Input: s = "abc"
  Output: 1
  Explanation:
  ​​​​​​​At index i = 1, the two compared positions coincide, so both characters are 'b'.
  No smaller index satisfies the condition, so the answer is 1.
  
  Example 3:
  Input: s = "abcdab"
  Output: -1
  Explanation:
  ​​​​​​​For every index i, the characters at positions i and n - i - 1 are different.
  Therefore, no valid index exists, so the answer is -1.
*/
impl Solution {
    pub fn first_matching_index(s: String) -> i32 {
        let bytes = s.as_bytes();
        let mid = bytes.len() / 2;

        for (i, (&left, &right)) in bytes.iter()
            .zip(bytes.iter().rev())
            .take(mid)
            .enumerate()
        {
            if left == right {
                return i as i32;
            }
        }

        if bytes.len() % 2 != 0 { mid as i32 } else { -1 }
    }
}
