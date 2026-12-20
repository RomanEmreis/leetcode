/*
  2104. Sum of Subarray Ranges
  
  You are given an integer array nums. The range of a subarray of nums is the difference between the largest and smallest element in the subarray.
  
  Return the sum of all subarray ranges of nums.
  
  A subarray is a contiguous non-empty sequence of elements within an array.
   
  Example 1:
  Input: nums = [1,2,3]
  Output: 4
  Explanation: The 6 subarrays of nums are the following:
  [1], range = largest - smallest = 1 - 1 = 0 
  [2], range = 2 - 2 = 0
  [3], range = 3 - 3 = 0
  [1,2], range = 2 - 1 = 1
  [2,3], range = 3 - 2 = 1
  [1,2,3], range = 3 - 1 = 2
  So the sum of all ranges is 0 + 0 + 0 + 1 + 1 + 2 = 4.
  
  Example 2:
  Input: nums = [1,3,3]
  Output: 4
  Explanation: The 6 subarrays of nums are the following:
  [1], range = largest - smallest = 1 - 1 = 0
  [3], range = 3 - 3 = 0
  [3], range = 3 - 3 = 0
  [1,3], range = 3 - 1 = 2
  [3,3], range = 3 - 3 = 0
  [1,3,3], range = 3 - 1 = 2
  So the sum of all ranges is 0 + 0 + 0 + 2 + 0 + 2 = 4.
  
  Example 3:
  Input: nums = [4,-2,-3,4,1]
  Output: 59
  Explanation: The sum of all subarray ranges of nums is 59.
*/
impl Solution {
    pub fn sub_array_ranges(nums: Vec<i32>) -> i64 {
        let cap = nums.len() + 1;
        let mut buf = [(0_i32, 0_i32); 1001];
        let (mut hi, mut lo) = (0, cap);
        let (mut ending, mut res) = (0_i64, 0_i64);

        for x in nums {
            let (mut max_count, mut min_count) = (1, 1);

            while hi > 0 && buf[hi - 1].0 <= x {
                hi -= 1;
                let (v, count) = buf[hi];
                ending += (i64::from(x) - i64::from(v)) * i64::from(count);
                max_count += count;
            }

            while lo < cap && buf[lo].0 >= x {
                let (v, count) = buf[lo];
                lo += 1;
                ending += (i64::from(v) - i64::from(x)) * i64::from(count);
                min_count += count;
            }

            buf[hi] = (x, max_count);
            hi += 1;
            lo -= 1;
            buf[lo] = (x, min_count);

            res += ending;
        }

        res
    }
}
