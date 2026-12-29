/*
  3530. Maximum Profit from Valid Topological Order in DAG
  
  You are given a Directed Acyclic Graph (DAG) with n nodes labeled from 0 to n - 1, represented by a 2D array edges, 
  where edges[i] = [ui, vi] indicates a directed edge from node ui to vi. Each node has an associated score given in an array score, where score[i] represents the score of node i.
  
  You must process the nodes in a valid topological order. Each node is assigned a 1-based position in the processing order.
  The profit is calculated by summing up the product of each node's score and its position in the ordering.
  
  Return the maximum possible profit achievable with an optimal topological order.
  
  A topological order of a DAG is a linear ordering of its nodes such that for every directed edge u → v, node u comes before v in the ordering.
  
  Example 1:
  Input: n = 2, edges = [[0,1]], score = [2,3]
  Output: 8
  Explanation:
  Node 1 depends on node 0, so a valid order is [0, 1].
  Node	Processing Order	Score	Multiplier	Profit Calculation
  0	1st	2	1	2 × 1 = 2
  1	2nd	3	2	3 × 2 = 6
  
  The maximum total profit achievable over all valid topological orders is 2 + 6 = 8.
  
  Example 2:
  Input: n = 3, edges = [[0,1],[0,2]], score = [1,6,3]
  Output: 25
  Explanation:
  Nodes 1 and 2 depend on node 0, so the most optimal valid order is [0, 2, 1].
  Node	Processing Order	Score	Multiplier	Profit Calculation
  0	1st	1	1	1 × 1 = 1
  2	2nd	3	2	3 × 2 = 6
  1	3rd	6	3	6 × 3 = 18
  
  The maximum total profit achievable over all valid topological orders is 1 + 6 + 18 = 25.
*/
impl Solution {
    pub fn max_profit(n: i32, edges: Vec<Vec<i32>>, score: Vec<i32>) -> i32 {
        let n = n as usize;
        let full = (1usize << n) - 1;
        let mut need = vec![0usize; n];

        for edge in edges {
            need[edge[1] as usize] |= 1usize << edge[0];
        }

        let mut dp = vec![0; full + 1];
        for mask in 0..full {
            let profit = dp[mask];
            if mask != 0 && profit == 0 {
                continue;
            }

            let position = mask.count_ones() as i32 + 1;
            let mut candidates = full ^ mask;
            while candidates != 0 {
                let v = candidates.trailing_zeros() as usize;
                let bit = 1usize << v;
                candidates ^= bit;

                if (need[v] & mask) == need[v] {
                    let next = mask | bit;
                    dp[next] = dp[next].max(profit + score[v] * position);
                }
            }
        }

        dp[full]
    }
}
