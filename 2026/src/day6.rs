use crate::utils;
use std::{
    collections::{HashMap, HashSet},
    println,
};
fn parse(input: &Vec<String>) -> HashMap<i32, HashSet<i32>> {
    let mut map: HashMap<i32, HashSet<i32>> = HashMap::new();
    for str in input {
        let splits: Vec<String> = str.split("-").map(|x| x.to_string()).collect();
        let connections: HashSet<i32> = splits[1]
            .split(",")
            .map(|x| x.parse::<i32>().unwrap())
            .collect();
        // println!("splits 0: {:?}, connections: n{:?}", splits[0], connections);
        let key = splits[0].parse::<i32>().unwrap();

        for conn in &connections {
            if key == 9 {
                println!("{:?}", map.get(&key));
            }
            map.entry(*conn).or_default().insert(key);
            map.entry(key).or_default().insert(*conn);
        }
        // println!("map: {:?}", map);
    }
    map
}

fn find_edges(map: &HashMap<i32, HashSet<i32>>) -> HashSet<i32> {
    let mut ans: HashSet<i32> = HashSet::new();
    for key in map.keys() {
        let set = map.get(key).unwrap();
        if set.len() < 4 {
            ans.insert(*key);
        }
    }
    ans
}
fn part1(input: Vec<String>) -> i32 {
    let map: HashMap<i32, HashSet<i32>> = parse(&input);
    // let edges = find_edges(&map);
    // if map.get(key) has 2 edges then corner, 3 then edge, and 4 then inner
    // pseudocode
    // for every point in map, if it has 4 edges then do something
    // visit all 4 nodes, add them to a queue "discovered"
    // add current node to visited
    // keep doing that until you hit edgees on all "fronts at the same time"
    // push back and popfront
    // the key idea is that the shortest path to the edge will be the same for the answer that I want
    // and so it won't matter if
    // shortest path dijkstras
    // each node, what is the shortest path to every edge
    // floyd warshalls
    // ASSUME THAT PART 2 MAKES THE UNWEIGHTED graph TO A WEIGHTED.
    // BECUASE OF THIS ASSUMPTION I HAVE DECIDED TO DO A FLOYD WARSHALL WHERE
    // I FIND PATH FROM EVERY NODE TO EVERY OTHER NODE
    // this allows us to get from paths index to map. for example 0 corresponds to key 6 or something idk.
    let mut index_to_key: Vec<i32> = vec![0; map.len()];
    let mut i = 0;
    for thing in &map {
        index_to_key[i] = *thing.0;
        i += 1;
    }
    // need to be able to go viceversa
    let mut key_to_index: HashMap<i32, i32> = HashMap::new();
    let mut j = 0;
    for key in &map {
        key_to_index.insert(*key.0, j);
        j += 1;
    }
    // this is for later
    let corners = find_edges(&map);
    // 2d array (from -> to) = shortest distance
    let mut dist = vec![vec![std::i32::MAX; map.len()]; map.len()];
    // all vertex to vertex have path 0
    // let mut q: VecDeque<(i32, i32)> = VecDeque::new(); // key + count which keeps track of how many nodes till edge

    // FOR EACH EDGE set PATHS = 1;
    println!("setup half of my ds");
    for key in &map {
        let connections: &HashSet<i32> = key.1;
        let from = *key_to_index.get(key.0).unwrap() as usize;
        for conn in connections {
            let to = *key_to_index.get(conn).unwrap() as usize;
            dist[from][to] = 1;
        }
        // FOR EACH VERTEX PATH TO ITSELF SET TO 0. IS THE OFFICIAL ALGORITHM. bUT BUT GONNA LEAVE IT
        dist[from][from] = 0; // self to self = 0
    }
    // println!("before: {:?}", dist);
    println!("before map was made");
    // floyd warshall copyied from wikipedia. https://en.wikipedia.org/wiki/Floyd%E2%80%93Warshall_algorithm
    let len = map.len();
    for k in 0..len {
        // intermediate
        if !corners.contains(&index_to_key[k]) {
            for i in 0..len {
                // from, if this is a corner skip this
                if !corners.contains(&index_to_key[i]) {
                    for j in 0..len {
                        if dist[i][k] != std::i32::MAX
                            && dist[k][j] != std::i32::MAX
                            && dist[i][j] > dist[i][k] + dist[k][j]
                        {
                            dist[i][j] = dist[i][k] + dist[k][j];
                        }
                    }
                }

                println!("{k}, {i}");
            }
        }
    }
    println!("after map was made");

    // NOW
    let mut ans: i32 = -1;
    for i in 0..len {
        let mut min_path = std::i32::MAX;
        let mut count = 0; // if count hits 4 for a min_path then we ahve found our golden child which is i
        let from_corner = corners.contains(&index_to_key[i]);
        if !from_corner {
            for j in 0..len {
                let target_corner = corners.contains(&index_to_key[j]);
                if dist[i][j] < min_path && target_corner && i != j
                {
                    count = 1;
                    min_path = dist[i][j]
                } else if dist[i][j] == min_path && target_corner && i != j
                {
                    count += 1;
                }
            }
            if count == 4 {
                ans = index_to_key[i]
            }
        }
    }
    ans
}
pub fn driver() {
    let ans = part1(utils::return_lines());
    println!("part1: {}", ans);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_eq;
    #[test]
    fn six_1() {
        let example: String = String::from(
            "7-8
            6-9,8
            1-4,6
            5-7,6,2
            9-2,4
            3-1
            8-3",
        );
        assert_eq!(part1(utils::get_vec_from_string(example)), 6);
    }
}
