/*
  2295. Replace Elements in an Array

  You are given a 0-indexed array nums that consists of n distinct positive integers. 
  Apply m operations to this array, where in the ith operation you replace the number operations[i][0] with operations[i][1].
  
  It is guaranteed that in the ith operation:
  
      operations[i][0] exists in nums.
      operations[i][1] does not exist in nums.
  
  Return the array obtained after applying all the operations.
  
  Example 1:
  Input: nums = [1,2,4,6], operations = [[1,3],[4,7],[6,1]]
  Output: [3,2,7,1]
  Explanation: We perform the following operations on nums:
  - Replace the number 1 with 3. nums becomes [3,2,4,6].
  - Replace the number 4 with 7. nums becomes [3,2,7,6].
  - Replace the number 6 with 1. nums becomes [3,2,7,1].
  We return the final array [3,2,7,1].
  
  Example 2:
  Input: nums = [1,2], operations = [[1,3],[2,1],[3,2]]
  Output: [2,1]
  Explanation: We perform the following operations to nums:
  - Replace the number 1 with 3. nums becomes [3,2].
  - Replace the number 2 with 1. nums becomes [3,1].
  - Replace the number 3 with 2. nums becomes [2,1].
  We return the array [2,1].
*/
use std::collections::HashMap;

impl Solution {
    pub fn array_change(mut nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
        let mut op = HashMap::with_capacity(operations.len());
        for o in operations.iter().rev() {
            let (x, y) = (o[0], o[1]);
            op.insert(x, op.get(&y).copied().unwrap_or(y));
        }

        for x in nums.iter_mut() {
            if let Some(&y) = op.get(x) {
                *x = y;
            }
        }
        
        nums
    }
}
