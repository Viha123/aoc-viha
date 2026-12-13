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
        if set.len() == 2 {
            println!("Possible corner: {key}");
        }
    }
    ans
}

fn get_key_from_index(map: &HashMap<i32, HashSet<i32>>) -> Vec<i32> {
    let mut index_to_key: Vec<i32> = vec![0; map.len()];
    let mut i = 0;
    for thing in map {
        index_to_key[i] = *thing.0;
        i += 1;
    }
    index_to_key
}

fn get_index_from_key(map: &HashMap<i32, HashSet<i32>>) -> HashMap<i32, i32> {
    let mut key_to_index: HashMap<i32, i32> = HashMap::new();
    let mut j = 0;
    for key in map {
        key_to_index.insert(*key.0, j);
        j += 1;
    }
    key_to_index
}
fn shortest_paths(
    map: &HashMap<i32, HashSet<i32>>,
    key_to_index: &HashMap<i32, i32>,
    dist: &mut Vec<Vec<i32>>,
) {
    let len = map.len();

    println!("setup half of my ds");
    for key in map {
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
    for k in 0..len {
        // intermediate
        // if !corners.contains(&index_to_key[k]) {
        for i in 0..len {
            // from, if this is a corner skip this
            // if !corners.contains(&index_to_key[i]) {
            for j in 0..len {
                if dist[i][k] != std::i32::MAX
                    && dist[k][j] != std::i32::MAX
                    && dist[i][j] > dist[i][k] + dist[k][j]
                {
                    dist[i][j] = dist[i][k] + dist[k][j];
                }
            }
            // }
        }
        // }
        println!("{k}");
    }
}
fn part1(input: Vec<String>) -> i32 {
    let map: HashMap<i32, HashSet<i32>> = parse(&input);
    // return 0;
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
    let index_to_key = get_key_from_index(&map);
    // need to be able to go viceversa
    let key_to_index = get_index_from_key(&map);

    // this is for later
    let corners = find_edges(&map);
    // 2d array (from -> to) = shortest distance
    let mut dist = vec![vec![std::i32::MAX; map.len()]; map.len()];
    // all vertex to vertex have path 0
    // let mut q: VecDeque<(i32, i32)> = VecDeque::new(); // key + count which keeps track of how many nodes till edge

    // FOR EACH EDGE set PATHS = 1;
    shortest_paths(&map, &key_to_index, &mut dist);
    let len = map.len();

    println!("after map was made");

    // from one of these corners I can find an intersection, and find that CORNER POINT
    // from that CORNER POINT find distance to 2026, using |x-cx| + |y-cy| = shohrtest_path_to_corenr (gives me fourth piont)

    // NOW
    let mut ans: i32 = -1;
    for i in 0..len {
        let mut min_path = std::i32::MAX;
        let mut count = 0; // if count hits 4 for a min_path then we ahve found our golden child which is i
        let from_corner = corners.contains(&index_to_key[i]);
        if !from_corner {
            for j in 0..len {
                let target_corner = corners.contains(&index_to_key[j]);
                if dist[i][j] < min_path && target_corner && i != j {
                    count = 1;
                    min_path = dist[i][j]
                } else if dist[i][j] == min_path && target_corner && i != j {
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
fn min_dist(a: i32, b: i32, dist: &mut Vec<Vec<i32>>) -> i32 {
    return dist[a as usize][b as usize];
}
// manhatten triangulation
struct ExtraInfo {
    x: i32,
    y: i32,
    key: i32, // node name
}
fn manhatten_distance(a: &(i32, i32), b: &(i32, i32)) -> i32 {
    (a.0 - b.0).abs() + (a.1 - b.1).abs()
}
// this is technically triliteration but we also ignore that
fn triangulate(
    target: i32,
    extra_info: &Vec<ExtraInfo>,
    dist: &mut Vec<Vec<i32>>,
    key_to_index: &HashMap<i32, i32>,
) -> Vec<(i32, i32)> {
    // takes in a target point first 2026
    // then checks if that target point has only one point where all 3 manhatten squares intersect
    // if it is then yaya
    // otherwise we send all poissible solutions.
    let mut coords: Vec<((i32, i32), i32)> = vec![
        (
            (47, 30),
            min_dist(*key_to_index.get(&1).unwrap(), target, dist),
        ),
        (
            (29, 59),
            min_dist(*key_to_index.get(&2).unwrap(), target, dist),
        ),
        (
            (56, 35),
            min_dist(*key_to_index.get(&3).unwrap(), target, dist),
        ),
    ];
    for info in extra_info {
        coords.push((
            (info.x, info.y),
            min_dist(info.key, target, dist),
        ));
    }
    println!("{:?}", coords);
    let mut points: Vec<(i32, i32)> = Vec::new();
    for y in 0..1681 {
        for x in 0..1681 {
            let mut correct = true;
            // if this point shares the sam emanhatten distnace with all the given coordinates it is a valid solution

            for c in &coords {
                if manhatten_distance(&c.0, &(x, y)) != c.1 {
                    correct = false;
                }
            }
            if correct {
                points.push((x, y));
            }
        }
    }
    return points;
}

fn part2(input: Vec<String>) -> (i32, i32) {
    let map: HashMap<i32, HashSet<i32>> = parse(&input);
    let corners = find_edges(&map);
    for i in 1..4 {
        let is_corner = corners.contains(&i);
        println!("{i} is corner? {is_corner}");
    }
    // Distance from 2026 to 1: 11
    // Distance from 2026 to 2: 36
    // Distance from 2026 to 3: 15
    // I found the manhatten distance NOT the shortest distance.... so none of my math works
    // used desmos to plot manhatten version of circle
    //
    let map: HashMap<i32, HashSet<i32>> = parse(&input);
    let index_to_key = get_key_from_index(&map);
    let key_to_index = get_index_from_key(&map);

    // this is for later
    let corners = find_edges(&map);
    let mut dist = vec![vec![std::i32::MAX; map.len()]; map.len()];
    // all vertex to vertex have path 0
    // let mut q: VecDeque<(i32, i32)> = VecDeque::new(); // key + count which keeps track of how many nodes till edge
    shortest_paths(&map, &key_to_index, &mut dist);

    println!("after map was made");
    // assert(points.len(), 13); // from desmos image
    let mut extra_info: Vec<ExtraInfo> = Vec::new();
    let target = key_to_index.get(&2026).unwrap();
    for (key, _) in map {
        let points = triangulate(*target, &extra_info, &mut dist, &key_to_index);
        if points.len() == 1 {
            return (points[0].0, points[0].1);
        }
        println!("Points len: {}", points.len());
        let other_target = key_to_index.get(&key).unwrap();
        let another = triangulate(*other_target, &extra_info, &mut dist, &key_to_index);
        if another.len() == 1 {
            println!("Found new data point: {},{}", another[0].0, another[0].1);
            extra_info.push(ExtraInfo {
                x: another[0].0,
                y: another[0].1,
                key: *other_target,
            })
        }
        println!("Other Points len: {}", another.len());
    }
    (-1, -1)
    // from that CORNER POINT find distance to 2026, using |x-cx| + |y-cy| = shohrtest_path_to_corenr (gives me fourth piont)
}
pub fn driver() {
    // we know part 1 is 625 we need that for part 2 but we aren't gonna use our trash algorithm to calcualte it
    // let ans = part1(utils::return_lines());
    // println!("part1: {}", ans);
    let ans2 = part2(utils::return_lines());
    println!("part2: {}{}", ans2.0, ans2.1);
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

    #[test]
    fn six_2() {
        let ans2 = part2(utils::return_lines());
        println!("part2: {}{}", ans2.0, ans2.1);
    }
}
