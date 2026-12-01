/*
  1201. Ugly Number III
  
  An ugly number is a positive integer that is divisible by a, b, or c.
  Given four integers n, a, b, and c, return the nth ugly number.
  
  Example 1:
  Input: n = 3, a = 2, b = 3, c = 5
  Output: 4
  Explanation: The ugly numbers are 2, 3, 4, 5, 6, 8, 9, 10... The 3rd is 4.
  
  Example 2:
  Input: n = 4, a = 2, b = 3, c = 4
  Output: 6
  Explanation: The ugly numbers are 2, 3, 4, 6, 8, 9, 10, 12... The 4th is 6.
  
  Example 3:
  Input: n = 5, a = 2, b = 11, c = 13
  Output: 10
  Explanation: The ugly numbers are 2, 4, 6, 8, 10, 11, 12, 13... The 5th is 10.
*/
impl Solution {
    pub fn nth_ugly_number(n: i32, a: i32, b: i32, c: i32) -> i32 {
        fn gcd(mut x: i64, mut y: i64) -> i64 {
            while y != 0 {
                (x, y) = (y, x % y);
            }
            x
        }

        fn lcm(x: i64, y: i64) -> i64 {
            (x / gcd(x, y)) * y
        }

        let (n, a, b, c) = (n as i64, a as i64, b as i64, c as i64);
        let (ab, ac, bc) = (lcm(a, b), lcm(a, c), lcm(b, c));
        let abc = lcm(ab, c);

        let mut lo = a.min(b).min(c);
        let mut hi = (n * lo).min(2_000_000_000);

        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            let count = mid / a + mid / b + mid / c
                - mid / ab - mid / ac - mid / bc + mid / abc;

            if count >= n {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }

        lo as i32
    }
}
