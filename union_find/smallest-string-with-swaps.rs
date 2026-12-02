/*
  1202. Smallest String With Swaps
  
  You are given a string s, and an array of pairs of indices in the string pairs where pairs[i] = [a, b] indicates 2 indices(0-indexed) of the string.
  You can swap the characters at any pair of indices in the given pairs any number of times.
  
  Return the lexicographically smallest string that s can be changed to after using the swaps.
  
  Example 1:
  Input: s = "dcab", pairs = [[0,3],[1,2]]
  Output: "bacd"
  Explaination: 
  Swap s[0] and s[3], s = "bcad"
  Swap s[1] and s[2], s = "bacd"
  
  Example 2:
  Input: s = "dcab", pairs = [[0,3],[1,2],[0,2]]
  Output: "abcd"
  Explaination: 
  Swap s[0] and s[3], s = "bcad"
  Swap s[0] and s[2], s = "acbd"
  Swap s[1] and s[2], s = "abcd"
  
  Example 3:
  Input: s = "cba", pairs = [[0,1],[1,2]]
  Output: "abc"
  Explaination: 
  Swap s[0] and s[1], s = "bca"
  Swap s[1] and s[2], s = "bac"
  Swap s[0] and s[1], s = "abc"
*/
impl Solution {
    pub fn smallest_string_with_swaps(s: String, pairs: Vec<Vec<i32>>) -> String {
        fn find(p: &mut [i32], mut x: usize) -> usize {
            while p[x] >= 0 {
                let up = p[x] as usize;
                if p[up] >= 0 { p[x] = p[up]; }
                x = p[x] as usize;
            }
            x
        }

        let mut bytes = s.into_bytes();
        let n = bytes.len();
        let mut p = vec![-1i32; n]; 

        for pair in pairs {
            let mut a = find(&mut p, pair[0] as usize);
            let mut b = find(&mut p, pair[1] as usize);
            if a == b { continue; }
            if p[a] > p[b] { std::mem::swap(&mut a, &mut b); }
            p[a] += p[b];
            p[b] = a as i32;
        }

        let mut start = 0i32;
        for i in 0..n {
            if p[i] < 0 {
                let size = -p[i];
                p[i] = -start - 1;
                start += size;
            } else {
                p[i] = find(&mut p, i) as i32;
            }
        }

        let mut order = vec![0u32; n];
        for i in 0..n {
            let r = if p[i] < 0 { i } else { p[i] as usize };
            order[(-p[r] - 1) as usize] = i as u32;
            p[r] -= 1;
        }

        let mut cnt = [0u32; 26];
        let mut k = 0;
        while k < n {
            let f = order[k] as usize;
            let r = if p[f] < 0 { f } else { p[f] as usize };
            let end = (-p[r] - 1) as usize;
            let group = &order[k..end];
            for &i in group { cnt[(bytes[i as usize] - b'a') as usize] += 1; }
            let mut c = 0;
            for &i in group {
                while cnt[c] == 0 { c += 1; }
                cnt[c] -= 1;
                bytes[i as usize] = b'a' + c as u8;
            }
            k = end;
        }

        String::from_utf8(bytes).unwrap()
    }
}
