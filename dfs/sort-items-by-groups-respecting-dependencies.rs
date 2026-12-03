/*
  1203. Sort Items by Groups Respecting Dependencies
  
  There are n items each belonging to zero or one of m groups where group[i] is the group that the i-th item belongs to and it's equal to -1 if the i-th item belongs to no group.
  The items and the groups are zero indexed. A group can have no item belonging to it.
  Return a sorted list of the items such that:
      The items that belong to the same group are next to each other in the sorted list.
      There are some relations between these items where beforeItems[i] is a list containing all the items that should come before the i-th item in the sorted array (to the left of the i-th item).
  
  Return any solution if there is more than one solution and return an empty list if there is no solution.
  
  Example 1:
  Input: n = 8, m = 2, group = [-1,-1,1,0,0,1,0,-1], beforeItems = [[],[6],[5],[6],[3,6],[],[],[]]
  Output: [6,3,4,1,5,2,0,7]
  
  Example 2:
  Input: n = 8, m = 2, group = [-1,-1,1,0,0,1,0,-1], beforeItems = [[],[6],[5],[6],[3],[],[4],[]]
  Output: []
  Explanation: This is the same as example 1 except that 4 needs to be before 6 in the sorted list.
*/
impl Solution {
    pub fn sort_items(n: i32, m: i32, group: Vec<i32>, before_items: Vec<Vec<i32>>) -> Vec<i32> {
        let n = n as usize;
        let mut vertices = n + m as usize;
        let group: Vec<usize> = group.into_iter().map(|g| {
            if g >= 0 {
                n + g as usize
            } else {
                let id = vertices;
                vertices += 1;
                id
            }
        }).collect();

        let mut edges = vec![Vec::new(); vertices];
        let mut pending = vec![0usize; vertices];

        for (v, required) in before_items.iter().enumerate() {
            for &u in required {
                let u = u as usize;
                let (from, to) = if group[u] == group[v] {
                    (u, v)
                } else {
                    (group[u], group[v])
                };
                edges[from].push(to);
                pending[to] += 1;
            }
        }

        let mut order = Vec::with_capacity(vertices);
        order.extend((0..vertices).filter(|&v| pending[v] == 0));
        let mut read = 0;
        while read < order.len() {
            let u = order[read];
            read += 1;
            for &v in &edges[u] {
                pending[v] -= 1;
                if pending[v] == 0 {
                    order.push(v);
                }
            }
        }
        if order.len() != vertices {
            return Vec::new();
        }

        let mut blocks = vec![Vec::new(); vertices - n];
        for &v in &order {
            if v < n {
                blocks[group[v] - n].push(v as i32);
            }
        }

        let mut result = Vec::with_capacity(n);
        for v in order {
            if v >= n {
                result.extend_from_slice(&blocks[v - n]);
            }
        }

        result
    }
}
