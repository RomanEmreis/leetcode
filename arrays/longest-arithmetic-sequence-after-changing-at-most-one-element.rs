/*
  3872. Longest Arithmetic Sequence After Changing At Most One Element
  
  You are given an integer array nums.
  A subarray is arithmetic if the difference between consecutive elements in the subarray is constant.
  
  You can replace at most one element in nums with any integer. Then, you select an arithmetic subarray from nums.
  
  Return an integer denoting the maximum length of the arithmetic subarray you can select.
  
  Example 1:
  Input: nums = [9,7,5,10,1]
  Output: 5
  Explanation:
      Replace nums[3] = 10 with 3. The array becomes [9, 7, 5, 3, 1].
      Select the subarray [9, 7, 5, 3, 1], which is arithmetic because consecutive elements have a common difference of -2.
  
  Example 2:
  Input: nums = [1,2,6,7]
  Output: 3
  Explanation:
      Replace nums[0] = 1 with -2. The array becomes [-2, 2, 6, 7].
      Select the subarray [-2, 2, 6, 7], which is arithmetic because consecutive elements have a common difference of 4.
*/
impl Solution {
    pub fn longest_arithmetic(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let (mut left, mut right_end, mut best) = (0, 0, 0);
    
        for i in 0..n {
            let start = i + 1;
            let right = if start == n {
                0
            } else {
                if start >= right_end {
                    right_end = Self::run_end(&nums, start);
                }
                (right_end - start + 1) as i32
            };
    
            best = best.max(Self::candidate(&nums, i, left, right));
    
            left = if i == 0 {
                1
            } else if i >= 2 && nums[i] - nums[i - 1] == nums[i - 1] - nums[i - 2] {
                left + 1
            } else {
                2
            };
        }
    
        best
    }
    
    fn run_end(a: &[i32], start: usize) -> usize {
        if start + 1 == a.len() {
            return start;
        }
    
        let d = a[start + 1] - a[start];
        let mut end = start + 1;
        while end + 1 < a.len() && a[end + 1] - a[end] == d {
            end += 1;
        }
        end
    }

    fn candidate(a: &[i32], i: usize, l: i32, r: i32) -> i32 {
        let one_side = l.max(r) + 1;
        if l == 0 || r == 0 {
            return one_side;
        }

        let gap = a[i + 1] - a[i - 1];
        if gap % 2 != 0 {
            return one_side;
        }

        let d = gap / 2;
        let take_l = if l > 1 && a[i - 1] - a[i - 2] == d { l } else { 1 };
        let take_r = if r > 1 && a[i + 2] - a[i + 1] == d { r } else { 1 };

        one_side.max(take_l + 1 + take_r)
    }
}
