use std::{
    collections::HashMap,
    fs::File,
    io::{self, Read},
    path::Path,
};

// dist_between() returns the space difference between the start and end
// characters, given the fixed roygbv layout. Is it ugly? Yes. Is it
// constant-time and fast? also yes.
fn dist_between(start: &char, end: &char) -> usize {
    match start {
        'r' => match end {
            'r' => 6,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unreachable!("Unexpected color character provided!"),
        },
        'o' => match end {
            'r' => 5,
            'o' => 6,
            'y' => 1,
            'g' => 2,
            'b' => 3,
            'v' => 4,
            _ => unreachable!("Unexpected color character provided!"),
        },
        'y' => match end {
            'r' => 4,
            'o' => 5,
            'y' => 6,
            'g' => 1,
            'b' => 2,
            'v' => 3,
            _ => unreachable!("Unexpected color character provided!"),
        },
        'g' => match end {
            'r' => 3,
            'o' => 4,
            'y' => 5,
            'g' => 6,
            'b' => 1,
            'v' => 2,
            _ => unreachable!("Unexpected color character provided!"),
        },
        'b' => match end {
            'r' => 2,
            'o' => 3,
            'y' => 4,
            'g' => 5,
            'b' => 6,
            'v' => 1,
            _ => unreachable!("Unexpected color character provided!"),
        },
        'v' => match end {
            'r' => 1,
            'o' => 2,
            'y' => 3,
            'g' => 4,
            'b' => 5,
            'v' => 6,
            _ => unreachable!("Unexpected color character provided!"),
        },
        _ => unreachable!("Unexpected color character provided!"),
    }
}

// read_lines() returns an iterator to the reader of the lines of the file at
// the path pointed to by `filename`
fn read_to_string<P>(filename: P) -> io::Result<String>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    let mut out_str = String::new();
    match io::BufReader::new(file).read_to_string(&mut out_str) {
        Ok(_) => Ok(out_str),
        Err(e) => Err(e),
    }
}

fn main() {
    let file_str = read_to_string("./input").expect("Failed to open input!");

    // Do constant-time operation for each character in file_str, so O(n)
    let sum: usize = file_str
        .trim()
        .chars()
        .fold((0 as usize, 'r'), |acc, char| {
            (acc.0 + dist_between(&acc.1, &char), char)
        })
        .0;
    // Final complexity: O(n)
    println!("Answer one: {}", sum);

    // Answer 2 has a deterministic best answer every time: it's 6 * count(r),
    // then, if there's any violets, it's + dist(r, v) + 6 * count(v), and
    // repeat in reverse order, rvbgyo. So, to answer this, we need the count
    // of each letter in the string, then to do some constant-time math.

    // Count each color, constructing a HashMap of their counts.
    // Complexity: O(n)
    let mut char_counts: HashMap<char, usize> = HashMap::with_capacity(6);
    for color in file_str.chars() {
        if let Some(entry) = char_counts.get_mut(&color) {
            *entry += 1;
        } else {
            char_counts.insert(color, 1);
        }
    }

    // Do the math according to the above formula. Complexity: O(1)
    let mut prev_color: char = 'r';
    let mut answer_two = 0;
    for color in "rvbgyo".chars() {
        // Ignore colors without counts
        if let Some(count) = char_counts.get(&color) {
            // Add the distance between the previous color and this color.
            answer_two += dist_between(&prev_color, &color);
            // Add the distance between all the copies of that same color.
            // Minus one because we took care of one in the dist_between()
            // call.
            answer_two += 6 * (count - 1);
            // Update prev_color
            prev_color = color;
        }
    }

    // Final complexity: O(n)
    println!("Answer two: {}", answer_two);
}
