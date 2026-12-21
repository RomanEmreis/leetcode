/*
  2060. Check if an Original String Exists Given Two Encoded Strings
  
  An original string, consisting of lowercase English letters, can be encoded by the following steps:
      Arbitrarily split it into a sequence of some number of non-empty substrings.
      Arbitrarily choose some elements (possibly none) of the sequence, and replace each with its length (as a numeric string).
      Concatenate the sequence as the encoded string.
  
  For example, one way to encode an original string "abcdefghijklmnop" might be:
      Split it as a sequence: ["ab", "cdefghijklmn", "o", "p"].
      Choose the second and third elements to be replaced by their lengths, respectively. The sequence becomes ["ab", "12", "1", "p"].
      Concatenate the elements of the sequence to get the encoded string: "ab121p".
  
  Given two encoded strings s1 and s2, consisting of lowercase English letters and digits 1-9 (inclusive), return true if there exists an original string that could be encoded as both s1 and s2. Otherwise, return false.
  
  Note: The test cases are generated such that the number of consecutive digits in s1 and s2 does not exceed 3.
  
  Example 1:
  Input: s1 = "internationalization", s2 = "i18n"
  Output: true
  Explanation: It is possible that "internationalization" was the original string.
  - "internationalization" 
    -> Split:       ["internationalization"]
    -> Do not replace any element
    -> Concatenate:  "internationalization", which is s1.
  - "internationalization"
    -> Split:       ["i", "nternationalizatio", "n"]
    -> Replace:     ["i", "18",                 "n"]
    -> Concatenate:  "i18n", which is s2
  
  Example 2:
  Input: s1 = "l123e", s2 = "44"
  Output: true
  Explanation: It is possible that "leetcode" was the original string.
  - "leetcode" 
    -> Split:      ["l", "e", "et", "cod", "e"]
    -> Replace:    ["l", "1", "2",  "3",   "e"]
    -> Concatenate: "l123e", which is s1.
  - "leetcode" 
    -> Split:      ["leet", "code"]
    -> Replace:    ["4",    "4"]
    -> Concatenate: "44", which is s2.
  
  Example 3:
  
  Input: s1 = "a5b", s2 = "c5b"
  Output: false
  Explanation: It is impossible.
  - The original string encoded as s1 must start with the letter 'a'.
  - The original string encoded as s2 must start with the letter 'c'.
*/
impl Solution {
    pub fn possibly_equals(s1: String, s2: String) -> bool {
        let width = 1999;
        let mut search = Search {
            a: s1.as_bytes(),
            b: s2.as_bytes(),
            width,
            offset: 999,
            seen: vec![0; (s1.len() + 1) * (s2.len() + 1) * width],
        };
        
        search.dfs(0, 0, 0)
    }
}

struct Search<'a> {
    a: &'a [u8],
    b: &'a [u8],
    width: usize,
    offset: i32,
    seen: Vec<u8>,
}

impl Search<'_> {
    fn dfs(&mut self, i: usize, j: usize, d: i32) -> bool {
        let (a, b) = (self.a, self.b);
        if i == a.len() && j == b.len() {
            return d == 0;
        }

        let id = (i * (b.len() + 1) + j) * self.width + (d + self.offset) as usize;
        if self.seen[id] != 0 {
            return false;
        }

        self.seen[id] = 1;

        if d <= 0 {
            let mut value = 0;
            for (p, &c) in a.iter().enumerate().skip(i) {
                if !c.is_ascii_digit() {
                    break;
                }
                value = value * 10 + i32::from(c - b'0');
                if self.dfs(p + 1, j, d + value) {
                    return true;
                }
            }
        }

        if d >= 0 {
            let mut value = 0;
            for (p, &c) in b.iter().enumerate().skip(j) {
                if !c.is_ascii_digit() {
                    break;
                }
                value = value * 10 + i32::from(c - b'0');
                if self.dfs(i, p + 1, d - value) {
                    return true;
                }
            }
        }

        match d.cmp(&0) {
            std::cmp::Ordering::Less => {
                i < a.len() && !a[i].is_ascii_digit() && self.dfs(i + 1, j, d + 1)
            }
            std::cmp::Ordering::Greater => {
                j < b.len() && !b[j].is_ascii_digit() && self.dfs(i, j + 1, d - 1)
            }
            std::cmp::Ordering::Equal => {
                i < a.len() && j < b.len() && !a[i].is_ascii_digit()
                    && a[i] == b[j] && self.dfs(i + 1, j + 1, 0)
            }
        }
    }
}
