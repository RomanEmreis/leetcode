/*
  3738. Longest Non-Decreasing Subarray After Replacing at Most One Element
  
  You are given an integer array nums.
  You are allowed to replace at most one element in the array with any other integer value of your choice.
  
  Return the length of the longest non-decreasing subarray that can be obtained after performing at most one replacement.
  
  An array is said to be non-decreasing if each element is greater than or equal to its previous one (if it exists).
  
  Example 1:
  Input: nums = [1,2,3,1,2]
  Output: 4
  Explanation:
  Replacing nums[3] = 1 with 3 gives the array [1, 2, 3, 3, 2].
  The longest non-decreasing subarray is [1, 2, 3, 3], which has a length of 4.
  
  Example 2:
  Input: nums = [2,2,2,2,2]
  Output: 5
  Explanation:
  All elements in nums are equal, so it is already non-decreasing and the entire nums forms a subarray of length 5.
*/
impl Solution {
    pub fn longest_subarray(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let (mut previous_start, mut start, mut best) = (0, 0, 1);

        while start < n {
            let mut end = start + 1;
            while end < n && nums[end - 1] <= nums[end] {
                end += 1;
            }

            let right = end - start;
            if start == 0 {
                best = right;
            } else {
                let left = start - previous_start;
                let join = left == 1
                    || right == 1
                    || nums[start - 2] <= nums[start]
                    || nums[start - 1] <= nums[start + 1];

                let candidate = if join { left + right } else { left.max(right) + 1 };
                best = best.max(candidate);
            }

            previous_start = start;
            start = end;
        }

        best as i32
    }
}
