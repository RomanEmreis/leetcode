/*
  2256. Minimum Average Difference
  
  You are given a 0-indexed integer array nums of length n.
  The average difference of the index i is the absolute difference between the average of the first i + 1 
  elements of nums and the average of the last n - i - 1 elements. Both averages should be rounded down to the nearest integer.
  
  Return the index with the minimum average difference. If there are multiple such indices, return the smallest one.
  
  Note:
      The absolute difference of two numbers is the absolute value of their difference.
      The average of n elements is the sum of the n elements divided (integer division) by n.
      The average of 0 elements is considered to be 0.
  
  Example 1:
  Input: nums = [2,5,3,9,5,3]
  Output: 3
  Explanation:
  - The average difference of index 0 is: |2 / 1 - (5 + 3 + 9 + 5 + 3) / 5| = |2 / 1 - 25 / 5| = |2 - 5| = 3.
  - The average difference of index 1 is: |(2 + 5) / 2 - (3 + 9 + 5 + 3) / 4| = |7 / 2 - 20 / 4| = |3 - 5| = 2.
  - The average difference of index 2 is: |(2 + 5 + 3) / 3 - (9 + 5 + 3) / 3| = |10 / 3 - 17 / 3| = |3 - 5| = 2.
  - The average difference of index 3 is: |(2 + 5 + 3 + 9) / 4 - (5 + 3) / 2| = |19 / 4 - 8 / 2| = |4 - 4| = 0.
  - The average difference of index 4 is: |(2 + 5 + 3 + 9 + 5) / 5 - 3 / 1| = |24 / 5 - 3 / 1| = |4 - 3| = 1.
  - The average difference of index 5 is: |(2 + 5 + 3 + 9 + 5 + 3) / 6 - 0| = |27 / 6 - 0| = |4 - 0| = 4.
  The average difference of index 3 is the minimum average difference so return 3.
  
  Example 2:
  Input: nums = [0]
  Output: 0
  Explanation:
  The only index is 0 so return 0.
  The average difference of index 0 is: |0 / 1 - 0| = |0 - 0| = 0.
*/
impl Solution {
    pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let total: i64 = nums.iter().map(|&x| x as i64).sum();
        let (mut left, mut best, mut res) = (0_i64, i64::MAX, 0usize);

        for (i, &x) in nums[..n - 1].iter().enumerate() {
            left += x as i64;
            let k = (i + 1) as i64;
            let diff = (left / k - (total - left) / (n as i64 - k)).abs();
            if diff < best {
                best = diff;
                res = i;
                if diff == 0 {
                    return i as i32;
                }
            }
        }

        if total / (n as i64) < best {
            res = n - 1;
        }
        res as i32
    }
}
