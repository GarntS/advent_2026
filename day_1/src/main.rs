use std::{
    collections::{BinaryHeap, HashMap},
    eprintln,
    fs::File,
    io::{self, BufRead},
    path::Path,
};

// struct with Ord implemented to contain (key, count) pairs to allow sorting
// by count
struct CountPair {
    pub key: usize,
    pub count: usize,
}

impl PartialEq for CountPair {
    fn eq(&self, other: &Self) -> bool {
        self.count == other.count
    }
}

impl Eq for CountPair {}

impl PartialOrd for CountPair {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.count.partial_cmp(&other.count)
    }
}

impl Ord for CountPair {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        std::cmp::Ord::cmp(&self.count, &other.count)
    }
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

// main() is the entrypoint
fn main() {
    // open the input as an iterator of lines, read them into ints
    let mut ints: Vec<usize> = Vec::new();
    if let Ok(lines) = read_lines("./input") {
        for line in lines.map_while(Result::ok) {
            ints.push(line.parse::<usize>().unwrap());
        }
    } else {
        eprintln!("Failed to read lines from input file! Exiting...");
        std::process::exit(1)
    }

    // we know there's exactly 6 types of things from the prompt
    let mut count_table: HashMap<usize, usize> = HashMap::with_capacity(6);
    // For each line in the input, do a hashmap lookup for the key. If already
    // in the map, increment its count. If not already in the map, insert it
    // with count 1.
    // Complexity: O(n)
    for key in ints {
        if let Some(count) = count_table.get_mut(&key) {
            *count += 1;
        } else {
            count_table.insert(key, 1);
        }
    }

    // Create a binary max heap out of the key/count pairs, sorted by count.
    // Complexity O(n*log(n))
    let mut counts: BinaryHeap<CountPair> = count_table
        .iter()
        .map(|(k, c)| CountPair {
            key: k.clone(),
            count: c.clone(),
        })
        .collect();

    // answer one is the keys with the 3 greatest counts multiplied together.
    // Pop the first 3 pairs off the max-heap an multiply.
    // Complexity O(1)
    let answer_one: usize =
        counts.pop().unwrap().key * counts.pop().unwrap().key * counts.pop().unwrap().key;

    // Final complexity: O(nlog(n))
    println!("Answer one: {}", answer_one);

    // Create a binary min heap out of the key/count pairs, sorted by count.
    // Complexity O(n*log(n))
    let mut counts_rev: BinaryHeap<core::cmp::Reverse<CountPair>> = count_table
        .drain()
        .map(|(k, c)| core::cmp::Reverse(CountPair { key: k, count: c }))
        .collect();

    // answer two is the keys with the 3 smallest counts multiplied together.
    // Pop the first 3 pairs off the min-heap an multiply.
    // Complexity O(1)
    let answer_two: usize = counts_rev.pop().unwrap().0.key
        * counts_rev.pop().unwrap().0.key
        * counts_rev.pop().unwrap().0.key;

    // Final complexity: O(nlog(n))
    println!("Answer two: {}", answer_two);
}
