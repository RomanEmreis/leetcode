/*
  2301. Match Substring After Replacement
  
  You are given two strings s and sub. You are also given a 2D character array mappings where mappings[i] = [oldi, newi] 
  indicates that you may perform the following operation any number of times:
      Replace a character oldi of sub with newi.
  
  Each character in sub cannot be replaced more than once.
  
  Return true if it is possible to make sub a substring of s by replacing zero or more characters according to mappings. Otherwise, return false.
  
  A substring is a contiguous non-empty sequence of characters within a string.
  
  Example 1:
  Input: s = "fool3e7bar", sub = "leet", mappings = [["e","3"],["t","7"],["t","8"]]
  Output: true
  Explanation: Replace the first 'e' in sub with '3' and 't' in sub with '7'.
  Now sub = "l3e7" is a substring of s, so we return true.
  
  Example 2:
  Input: s = "fooleetbar", sub = "f00l", mappings = [["o","0"]]
  Output: false
  Explanation: The string "f00l" is not a substring of s and no replacements can be made.
  Note that we cannot replace '0' with 'o'.
  
  Example 3:
  Input: s = "Fool33tbaR", sub = "leetd", mappings = [["e","3"],["t","7"],["t","8"],["d","b"],["p","b"]]
  Output: true
  Explanation: Replace the first and second 'e' in sub with '3' and 'd' in sub with 'b'.
  Now sub = "l33tb" is a substring of s, so we return true.
*/
impl Solution {
    pub fn match_replacement(s: String, sub: String, mappings: Vec<Vec<char>>) -> bool {
        let m = sub.len();
        let w = (m + 63) / 64;
        let masks = Self::build_masks(sub.as_bytes(), &mappings, w);
        let mut state = vec![0_u64; w];
        let end = 1_u64 << ((m - 1) % 64);

        for c in s.bytes() {
            let offset = usize::from(c) * w;
            let row = &masks[offset..offset + w];
            let mut carry = 1;

            for (slot, &allowed) in state.iter_mut().zip(row) {
                let old = *slot;
                *slot = ((old << 1) | carry) & allowed;
                carry = old >> 63;
            }

            if state[w - 1] & end != 0 {
                return true;
            }
        }

        false
    }

    fn build_masks(sub: &[u8], mappings: &[Vec<char>], w: usize) -> Vec<u64> {
        let mut literal = vec![0_u64; 128 * w];

        for (j, &c) in sub.iter().enumerate() {
            literal[usize::from(c) * w + j / 64] |= 1_u64 << (j % 64);
        }

        let mut masks = literal.clone();
        for pair in mappings {
            let from = pair[0] as usize * w;
            let to = pair[1] as usize * w;

            for (dst, &src) in masks[to..to + w]
                .iter_mut()
                .zip(&literal[from..from + w])
            {
                *dst |= src;
            }
        }

        masks
    }
}
