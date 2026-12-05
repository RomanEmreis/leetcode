/*
  3561. Resulting String After Adjacent Removals
  
  You are given a string s consisting of lowercase English letters.
  You must repeatedly perform the following operation while the string s has at least two consecutive characters:
      Remove the leftmost pair of adjacent characters in the string that are consecutive in the alphabet, in either order (e.g., 'a' and 'b', or 'b' and 'a').
      Shift the remaining characters to the left to fill the gap.
  
  Return the resulting string after no more operations can be performed.
  
  Note: Consider the alphabet as circular, thus 'a' and 'z' are consecutive.
  
  Example 1:
  Input: s = "abc"
  Output: "c"
  Explanation:
      Remove "ab" from the string, leaving "c" as the remaining string.
      No further operations are possible. Thus, the resulting string after all possible removals is "c".
  
  Example 2:
  Input: s = "adcb"
  Output: ""
  Explanation:
      Remove "dc" from the string, leaving "ab" as the remaining string.
      Remove "ab" from the string, leaving "" as the remaining string.
      No further operations are possible. Thus, the resulting string after all possible removals is "".
  
  Example 3:
  Input: s = "zadb"
  Output: "db"
  Explanation:
      Remove "za" from the string, leaving "db" as the remaining string.
      No further operations are possible. Thus, the resulting string after all possible removals is "db".
*/
impl Solution {
    pub fn resulting_string(s: String) -> String {
        let mut stack: Vec<u8> = Vec::with_capacity(s.len());

        for c in s.bytes() {
            if let Some(&last) = stack.last() {
                let d = last.abs_diff(c);
                if d == 1 || d == 25 {
                    stack.pop();
                    continue;
                }
            }
            stack.push(c);
        }

        String::from_utf8(stack).expect("only lowercase ASCII letters")
    }
}
