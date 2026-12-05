use std::{
    fs::File,
    io::{self, BufRead},
    path::Path,
};

// read_lines() returns an iterator to the reader of the lines of the file at
// the path pointed to by `filename`
fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

// shortest_instruction_seq() returns the shortest sequence of instructions
// that can be used to reproduce this sequence
pub fn shortest_instruction_seq(seq_str: &str) -> String {
    // the max length is 8, so we're going to be stupid about this and
    // n^2 this shit
    'length_loop: for candidate_len in 1..seq_str.len() {
        let mut candidate: Vec<char> = ['?'].repeat(candidate_len);
        for (idx, color) in seq_str.char_indices() {
            // ignore wildcards
            if color == '?' {
                continue;
            }

            let cur_val = candidate[idx % candidate_len];
            if cur_val == '?' {
                // set that slot
                candidate[idx % candidate_len] = color
            } else if cur_val == color {
                // do nothing
            } else {
                // if already set to another candidate color, we have a
                // collision and this length is invalid, so try the next
                continue 'length_loop;
            }
        }

        // if we got here, candidate is a winner!
        return candidate.iter().collect();
    }

    // If we couldn't find a substring, the answer is the whole string
    seq_str.to_string()
}

fn main() {
    // open the input as an iterator of lines, read them into ints
    if let Ok(lines) = read_lines("./input") {
        let n_insns: usize = lines
            .map_while(Result::ok)
            .map(|line| {
                println!(
                    "{} : {}",
                    line.trim(),
                    shortest_instruction_seq(line.trim())
                );
                shortest_instruction_seq(line.trim()).len()
            })
            .sum();
        println!("Part one: {}", n_insns);
    } else {
        eprintln!("Failed to read lines from input file! Exiting...");
        std::process::exit(1)
    }

    // open the input as an iterator of lines, read them into ints
    if let Ok(lines) = read_lines("./input") {
        let big_str: String = lines
            .map_while(Result::ok)
            .map(|line| line.trim().to_string())
            .fold(String::new(), |a, b| a + &b);
        println!("Part two: {}", shortest_instruction_seq(&big_str).len());
    } else {
        eprintln!("Failed to read lines from input file! Exiting...");
        std::process::exit(1)
    }
}
