/*
  2097. Valid Arrangement of Pairs
  
  You are given a 0-indexed 2D integer array pairs where pairs[i] = [starti, endi]. An arrangement of pairs is valid if for every index i where 1 <= i < pairs.length, we have endi-1 == starti.
  
  Return any valid arrangement of pairs.
  
  Note: The inputs will be generated such that there exists a valid arrangement of pairs.
  
  Example 1:
  Input: pairs = [[5,1],[4,5],[11,9],[9,4]]
  Output: [[11,9],[9,4],[4,5],[5,1]]
  Explanation:
  This is a valid arrangement since endi-1 always equals starti.
  end0 = 9 == 9 = start1 
  end1 = 4 == 4 = start2
  end2 = 5 == 5 = start3
  
  Example 2:
  Input: pairs = [[1,3],[3,2],[2,1]]
  Output: [[1,3],[3,2],[2,1]]
  Explanation:
  This is a valid arrangement since endi-1 always equals starti.
  end0 = 3 == 3 = start1
  end1 = 2 == 2 = start2
  The arrangements [[2,1],[1,3],[3,2]] and [[3,2],[2,1],[1,3]] are also valid.
  
  Example 3:
  Input: pairs = [[1,2],[1,3],[2,1]]
  Output: [[1,2],[2,1],[1,3]]
  Explanation:
  This is a valid arrangement since endi-1 always equals starti.
  end0 = 2 == 2 = start1
  end1 = 1 == 1 = start2
*/
use std::collections::HashMap;

#[derive(Default)]
struct Vertex {
    head: u32,
    balance: i32,
}

fn vertex_id(
    key: i32,
    ids: &mut HashMap<i32, usize>,
    vertices: &mut Vec<Vertex>,
) -> usize {
    *ids.entry(key).or_insert_with(|| {
        let id = vertices.len();
        vertices.push(Vertex::default());
        id
    })
}

impl Solution {
    pub fn valid_arrangement(mut pairs: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let n = pairs.len();
        let mut ids = HashMap::new();
        let mut vertices = Vec::with_capacity(n + 1);
        let mut arcs: Vec<(u32, u32)> = Vec::with_capacity(n); // (to, next)

        for (i, edge) in pairs.iter().enumerate() {
            let a = vertex_id(edge[0], &mut ids, &mut vertices);
            let b = vertex_id(edge[1], &mut ids, &mut vertices);

            arcs.push((b as u32, vertices[a].head));
            vertices[a].head = (i + 1) as u32;
            vertices[a].balance += 1;
            vertices[b].balance -= 1;
        }

        let start = vertices.iter().position(|v| v.balance == 1).unwrap_or(0);
        drop(ids);

        let mut path: Vec<u32> = Vec::with_capacity(n);
        let mut result = vec![Vec::new(); n];
        let mut write = n;

        loop {
            let v = path
                .last()
                .map_or(start, |&e| arcs[(e - 1) as usize].0 as usize);

            let e = vertices[v].head;
            if e != 0 {
                vertices[v].head = arcs[(e - 1) as usize].1;
                path.push(e);
            } else if let Some(done) = path.pop() {
                write -= 1;
                result[write] = std::mem::take(&mut pairs[(done - 1) as usize]);
            } else {
                return result;
            }
        }
    }
}
