use std::{
    cmp::Ordering,
    collections::{
        BinaryHeap, HashMap,
        hash_map::Entry::{Occupied, Vacant},
    },
    fs::File,
    io::{self, BufRead},
    path::Path,
};

use petgraph::{
    algo::Measure,
    graph::NodeIndex,
    stable_graph::StableUnGraph,
    visit::{EdgeRef, IntoEdges, VisitMap, Visitable},
};

/// `MinScored<K, T>` holds a score `K` and a scored object `T` in
/// a pair for use with a `BinaryHeap`.
///
/// `MinScored` compares in reverse order by the score, so that we can
/// use `BinaryHeap` as a min-heap to extract the score-value pair with the
/// least score.
///
/// **Note:** `MinScored` implements a total order (`Ord`), so that it is
/// possible to use float types as scores.
#[derive(Copy, Clone, Debug)]
pub struct MinScored<K, T>(pub K, pub T);

impl<K: PartialOrd, T> PartialEq for MinScored<K, T> {
    #[inline]
    fn eq(&self, other: &MinScored<K, T>) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl<K: PartialOrd, T> Eq for MinScored<K, T> {}

impl<K: PartialOrd, T> PartialOrd for MinScored<K, T> {
    #[inline]
    fn partial_cmp(&self, other: &MinScored<K, T>) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<K: PartialOrd, T> Ord for MinScored<K, T> {
    #[inline]
    fn cmp(&self, other: &MinScored<K, T>) -> Ordering {
        let a = &self.0;
        let b = &other.0;
        if a == b {
            Ordering::Equal
        } else if a < b {
            Ordering::Greater
        } else if a > b {
            Ordering::Less
        } else if a.ne(a) && b.ne(b) {
            // these are the NaN cases
            Ordering::Equal
        } else if a.ne(a) {
            // Order NaN less, so that it is last in the MinScore order
            Ordering::Less
        } else {
            Ordering::Greater
        }
    }
}

// Dijkstra's shortest path algorithm, with multiple goals that must be satisfied
pub fn djikstra_multi_goal<G, K>(
    graph: G,
    start: G::NodeId,
    goals: &[G::NodeId],
    edge_cost: K,
) -> HashMap<G::NodeId, K>
where
    G: IntoEdges + Visitable,
    G::NodeId: Eq + std::hash::Hash,
    K: Measure + Copy,
{
    let mut visited = graph.visit_map();
    let mut scores = HashMap::new();
    //let mut predecessor = HashMap::new();
    let mut visit_next = BinaryHeap::new();
    let zero_score = K::default();
    scores.insert(start, zero_score);
    visit_next.push(MinScored(zero_score, start));
    let mut remaining_goals: Vec<G::NodeId> = goals.to_vec();
    while let Some(MinScored(node_score, node)) = visit_next.pop() {
        if visited.is_visited(&node) {
            continue;
        }
        // if we found one of our goals, remove it from the remaining_goals vec
        if remaining_goals.contains(&node) {
            remaining_goals.retain(|&x| x != node);
        }
        // if no goals remain, we found all of em, return early
        if remaining_goals.is_empty() {
            break;
        }
        for edge in graph.edges(node) {
            let next = edge.target();
            if visited.is_visited(&next) {
                continue;
            }
            let next_score = node_score + edge_cost;
            match scores.entry(next) {
                Occupied(ent) => {
                    if next_score < *ent.get() {
                        *ent.into_mut() = next_score;
                        visit_next.push(MinScored(next_score, next));
                        //predecessor.insert(next.clone(), node.clone());
                    }
                }
                Vacant(ent) => {
                    ent.insert(next_score);
                    visit_next.push(MinScored(next_score, next));
                    //predecessor.insert(next.clone(), node.clone());
                }
            }
        }
        visited.visit(node);
    }

    // Yield our vec of scores
    scores
}

// read_lines() returns an iterator to the reader of the lines of the file at
// the path pointed to by `filename`
fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

// extract_pairs() extracts all edge id pairs from a given input line
fn extract_pairs(line: String) -> Vec<(u32, u32)> {
    let lhs_id: u32 = line
        .trim()
        .split('-')
        .next()
        .expect("No lhs after split!")
        .parse::<u32>()
        .expect("Failed to parse lhs_id!");

    line.trim()
        .split('-')
        .nth(1)
        .expect("No rhs after split!")
        .split(',')
        .map(|rhs_str| rhs_str.parse::<u32>().expect("Failed to parse rhs_id!"))
        .map(|rhs_id| (lhs_id, rhs_id))
        .collect()
}

fn main() {
    // open the input as an iterator of lines, read them into ints
    let mut edges: Vec<(u32, u32)> = Vec::new();
    if let Ok(lines) = read_lines("./input") {
        // Extend edges with the edges recovered from this line
        edges.extend(lines.map_while(Result::ok).map(extract_pairs).flatten());
    } else {
        eprintln!("Failed to read lines from input file! Exiting...");
        std::process::exit(1)
    }

    let mut light_graph = StableUnGraph::<u32, ()>::from_edges(&edges);

    // For some reason, the list of node ids from the puzzle input is
    // noncontiguous. Petgraph's from_edges() will create empty nodes for
    // every node id in the range [0, max_in_edge_list]. This leaves a bunch
    // of disconnected nodes with no edges. Remove any nodes that don't have
    // edges to make iterating nodes simpler. Should be O(n)
    let indices_to_remove: Vec<NodeIndex> = light_graph
        .node_indices()
        .filter(|idx| light_graph.edges(*idx).count() == 0)
        .collect();
    for idx in indices_to_remove {
        light_graph.remove_node(idx);
    }

    // O(ve)
    let corner_indecies: Vec<NodeIndex> = light_graph
        .node_indices()
        .filter(|idx| light_graph.edges(*idx).count() == 2)
        .collect();
    assert!(corner_indecies.len() == 4);

    let mut corner_dists: HashMap<NodeIndex, (usize, usize, usize, usize)> = HashMap::new();
    // O(v)
    for node in light_graph.node_indices() {
        // O(e + vlogv)
        let djikstra_res: HashMap<NodeIndex, usize> =
            djikstra_multi_goal(&light_graph, node, &corner_indecies, 1);
        let mut corner_iter = corner_indecies.iter();
        corner_dists.insert(
            node,
            (
                *djikstra_res
                    .get(corner_iter.next().unwrap())
                    .expect("Failed to find route to corner 0!"),
                *djikstra_res
                    .get(corner_iter.next().unwrap())
                    .expect("Failed to find route to corner 1!"),
                *djikstra_res
                    .get(corner_iter.next().unwrap())
                    .expect("Failed to find route to corner 2!"),
                *djikstra_res
                    .get(corner_iter.next().unwrap())
                    .expect("Failed to find route to corner 3!"),
            ),
        );
    }

    // the center is the node who has an equal distance to each corner
    // O(v)
    let center_idx: NodeIndex = corner_dists
        .iter()
        .find(|x| x.1.0 == x.1.1 && x.1.1 == x.1.2 && x.1.2 == x.1.3)
        .unwrap()
        .0
        .clone();

    // Final complexity: O(v + ve + v(e + vlogv))
    println!("Answer one: {:?}", &center_idx);

    // From the prompt:
    // The light with ID 1 goes at coordinates 47,30.
    // The light with ID 2 goes at coordinates 29,59.
    // The light with ID 3 goes at coordinates 56,35.
    // Part 2: What are the coords of Node #2026?
    let coords_1: (usize, usize) = (47, 30);
    let _coords_2: (usize, usize) = (29, 59);
    let _coords_3: (usize, usize) = (56, 35);

    // Since we know what nodes are the corners, we can:
    // 1. Calc manhattan_dist(1, corners)
    // 2. Calc manhattan_dist(2, corners)
    // 3. Calc manhattan_dist(2026, corners)
    // 4. Use manhattan distances between 1/2 and the corners to figure out
    //    which corner is which
    // 5. Use 2 adjacent corners (topL and topR in our case) to determine the
    //    coordinates of node ID 2026.
    // Complexity: e + vlogv
    let corner_djikstra_res_1: HashMap<NodeIndex, usize> =
        djikstra_multi_goal(&light_graph, NodeIndex::new(1), &corner_indecies, 1);
    // Complexity: e + vlogv
    let corner_djikstra_res_2: HashMap<NodeIndex, usize> =
        djikstra_multi_goal(&light_graph, NodeIndex::new(2), &corner_indecies, 1);
    // Complexity: e + vlogv
    let corner_djikstra_res_goal: HashMap<NodeIndex, usize> =
        djikstra_multi_goal(&light_graph, NodeIndex::new(2026), &corner_indecies, 1);

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    enum Corner {
        TopLeft,
        TopRight,
        BottomLeft,
        BottomRight,
    }

    fn identify_corner(dist_1: usize, dist_2: usize) -> Option<Corner> {
        match dist_1 as isize - dist_2 as isize {
            -11 => Some(Corner::TopLeft),
            -47 => Some(Corner::TopRight),
            47 => Some(Corner::BottomLeft),
            11 => Some(Corner::BottomRight),
            _ => None,
        }
    }

    let corners: HashMap<NodeIndex, Corner> = corner_indecies
        .iter()
        .map(|idx| {
            (
                *idx,
                identify_corner(
                    corner_djikstra_res_1
                        .get(idx)
                        .expect("Failed to find path from corner->1")
                        .clone(),
                    corner_djikstra_res_2
                        .get(idx)
                        .expect("Failed to find path from corner->2")
                        .clone(),
                )
                .expect("Couldn't find corner from dists!"),
            )
        })
        .collect();

    let top_l: NodeIndex = corners
        .iter()
        .find(|(_, corner)| **corner == Corner::TopLeft)
        .expect("No Top-Left corner found!")
        .0
        .clone();
    let top_r: NodeIndex = corners
        .iter()
        .find(|(_, corner)| **corner == Corner::TopRight)
        .expect("No Top-Left corner found!")
        .0
        .clone();

    let delta_l =
        corner_djikstra_res_goal[&top_l] as isize - corner_djikstra_res_1[&top_l] as isize;

    let delta_r =
        corner_djikstra_res_goal[&top_r] as isize - corner_djikstra_res_1[&top_r] as isize;

    assert_eq!((delta_l - delta_r) % 2, 0);

    let x = coords_1.0 as isize + (delta_l - delta_r) / 2;
    let y = coords_1.1 as isize + (delta_l + delta_r) / 2;

    // Final complexity O(3(e + vlogv))
    println!("Answer two: {:?}", (x, y));
}
