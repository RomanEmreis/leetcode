/*
  1992. Find All Groups of Farmland
  
  You are given a 0-indexed m x n binary matrix land where a 0 represents a hectare of forested land and a 1 represents a hectare of farmland.
  
  To keep the land organized, there are designated rectangular areas of hectares that consist entirely of farmland.
  These rectangular areas are called groups. No two groups are adjacent, meaning farmland in one group is not four-directionally adjacent to another farmland in a different group.
  
  land can be represented by a coordinate system where the top left corner of land is (0, 0) and the bottom right corner of land is (m-1, n-1).
  Find the coordinates of the top left and bottom right corner of each group of farmland. A group of farmland with a top left corner at (r1, c1) and a bottom right corner at (r2, c2) is represented by the 4-length array [r1, c1, r2, c2].
  
  Return a 2D array containing the 4-length arrays described above for each group of farmland in land. If there are no groups of farmland, return an empty array. You may return the answer in any order.
  
  Example 1:
  Input: land = [[1,0,0],[0,1,1],[0,1,1]]
  Output: [[0,0,0,0],[1,1,2,2]]
  Explanation:
  The first group has a top left corner at land[0][0] and a bottom right corner at land[0][0].
  The second group has a top left corner at land[1][1] and a bottom right corner at land[2][2].
  
  Example 2:
  Input: land = [[1,1],[1,1]]
  Output: [[0,0,1,1]]
  Explanation:
  The first group has a top left corner at land[0][0] and a bottom right corner at land[1][1].
  
  Example 3:
  Input: land = [[0]]
  Output: []
  Explanation:
  There are no groups of farmland.
*/
impl Solution {
    pub fn find_farmland(land: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let m = land.len();
        let n = land[0].len();
        
        let mut res = Vec::new();

        for (r, row) in land.iter().enumerate() {
            for (c, &cell) in row.iter().enumerate() {
                if cell == 0
                    || (c > 0 && row[c - 1] == 1)
                    || (r > 0 && land[r - 1][c] == 1)
                {
                    continue;
                }

                let mut right = c + 1;
                while right < n && row[right] == 1 {
                    right += 1;
                }

                let mut bottom = r + 1;
                while bottom < m && land[bottom][c] == 1 {
                    bottom += 1;
                }

                res.push(vec![
                    r as i32, c as i32, (bottom - 1) as i32, (right - 1) as i32,
                ]);
            }
        }

        res
    }
}
