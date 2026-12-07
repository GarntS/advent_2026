use std::{collections::HashMap, fs::File, io::Read, num::ParseIntError};

// Struct representihg the operation performed by a single fancy microwave button
#[derive(PartialEq, Eq, Clone, Hash, Debug)]
enum MicrowaveOp {
    Append { digit: usize },
    Mul { factor: usize },
    Div { divisor: usize },
    Replace { old: String, new: String },
    Octal,
    Bksp,
}

impl MicrowaveOp {
    // execute() performs the operation represented by &self on the screen
    // state represented by `state`, returning the result
    pub fn execute(&self, state: &str) -> Result<String, ParseIntError> {
        match self {
            MicrowaveOp::Append { digit } => match state {
                "0" => Ok(digit.to_string()),
                _ => Ok(state.to_string() + &digit.to_string()),
            },
            MicrowaveOp::Mul { factor } => Ok((state.parse::<usize>()? * factor).to_string()),
            MicrowaveOp::Div { divisor } => Ok((state.parse::<usize>()? / divisor).to_string()),
            MicrowaveOp::Replace { old, new } => Ok(state.replace(old, new)),
            MicrowaveOp::Octal => {
                let state_num: usize = state.parse::<usize>()?;
                Ok(format!("{state_num:o}"))
            }
            MicrowaveOp::Bksp => match state.len() {
                0 | 1 => Ok("0".to_string()),
                a => Ok(state[..a - 1].to_owned()),
            },
        }
    }

    // is_noop() returns true if executing this op will be a no-op in and of
    // itself, or be a no-op because it will negate the previous operation.
    // If so, we can ignore the sequence in our search tree
    pub fn is_noop(&self, prev: Option<&MicrowaveOp>, value: &str) -> bool {
        match self {
            MicrowaveOp::Append { digit: _ } => false,
            MicrowaveOp::Mul { factor } => *factor == 1 || value == "0",
            MicrowaveOp::Div { divisor } => {
                if *divisor == 1 {
                    // div by 1 is a no-op
                    true
                } else if value == "0" {
                    // div 0 by anything is a no-op
                    true
                } else {
                    // if the previous op was a mul, and its factor = this op's
                    // divisor, it'd be x * A / A, which is a no-op.
                    if let Some(MicrowaveOp::Mul { factor }) = prev {
                        factor == divisor
                    } else {
                        false
                    }
                }
            }
            MicrowaveOp::Replace { old, new } => {
                if old == new {
                    // if old and new are the same value, it's a no-op
                    return true;
                } else if !value.contains(old) {
                    // if old isn't in the value, it's a no-op
                    return true;
                } else {
                    false
                }
            }
            // Octal is only a no-op for values that have the same
            // representation in octal and hex, which is [0,7].
            MicrowaveOp::Octal => {
                match value
                    .parse::<usize>()
                    .expect("Failed to parse usize from value!")
                {
                    0..7 => true,
                    _ => false,
                }
            }
            MicrowaveOp::Bksp => {
                // if the previous op was an append, this will wack it out. no-op
                if let Some(MicrowaveOp::Append { digit: _ }) = prev {
                    true
                } else {
                    // if the value is 0, backspace is also a no-op
                    if value == "0" { true } else { false }
                }
            }
        }
    }
}

impl TryFrom<&str> for MicrowaveOp {
    type Error = &'static str;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let trimmed = value.trim();
        // make sure the length is at least 3
        if trimmed.len() < 3 {
            return Err("Parsed str has insufficient length! (len < 3)");
        }

        // make sure the op is wrapped in []
        if trimmed.chars().next().unwrap() != '[' || trimmed.chars().last().unwrap() != ']' {
            return Err("Parsed str not wrapped in []");
        }

        // fetch the opcode by dropping the wrapping square brackets
        let opcode: &str = &trimmed[1..&trimmed.len() - 1];

        // match fixed opcodes exactly
        match opcode {
            // It's in the format of an Octal op: [oct]
            "oct" => return Ok(MicrowaveOp::Octal),
            // It's in the format of an Bksp op: [bksp]
            "bksp" => return Ok(MicrowaveOp::Bksp),
            _ => {}
        }

        // check different ops based on the length of the opcode str
        match opcode.len() {
            1 => {
                // It's in the format of an append op: [A]
                if let Ok(opcode_digit) = opcode.parse::<usize>() {
                    Ok(MicrowaveOp::Append {
                        digit: opcode_digit,
                    })
                } else {
                    Err("Failed to parse digit from Append opcode!")
                }
            }
            2 => match opcode.chars().next() {
                Some('*') => {
                    // It's in the format of a mul op: [*A]
                    if let Ok(opcode_digit) = opcode[1..].parse::<usize>() {
                        Ok(MicrowaveOp::Mul {
                            factor: opcode_digit,
                        })
                    } else {
                        Err("Failed to parse digit from Mul opcode!")
                    }
                }
                Some('/') => {
                    // It's in the format of a div op: [/A]
                    if let Ok(opcode_digit) = opcode[1..].parse::<usize>() {
                        Ok(MicrowaveOp::Div {
                            divisor: opcode_digit,
                        })
                    } else {
                        Err("Failed to parse digit from Div opcode!")
                    }
                }
                _ => Err("Unexpected char at first index in 2-len opcode!"),
            },
            4 => {
                // It's in the format of a replace op: [A->B]
                // Check for the ->
                if &opcode[1..3] == "->" {
                    // Try parsing the old digit
                    if let Ok(old) = opcode[..1].parse::<usize>() {
                        // Try parsing the new digit
                        if let Ok(new) = opcode[3..4].parse::<usize>() {
                            Ok(MicrowaveOp::Replace {
                                old: old.to_string(),
                                new: new.to_string(),
                            })
                        } else {
                            Err("Failed to parse digit B from Replace opcode!")
                        }
                    } else {
                        Err("Failed to parse digit A from Replace opcode!")
                    }
                } else {
                    Err("-> missing in 4-len opcode!")
                }
            }
            _ => Err("Unexpected opcode len!"),
        }
    }
}

// unique_values_for_ops() returns all unique possible values for every state
// that can be reached using any sequence of at most `max_depth` opcodes. If
// If `max_depth` is None, it will do so with infinite depth
// so recursively, with `depth` being nonzero in recursive iterations.
// Callers should call this with None for `prev_op` and `cur_depth`

fn unique_values_for_ops(
    ops: &[MicrowaveOp],
    max_depth: Option<usize>,
    cur_value: Option<&str>,
    prev_op: Option<MicrowaveOp>,
    cur_depth: Option<usize>,
    max_value_len: Option<usize>,
    unique_values: Option<HashMap<String, usize>>,
) -> Result<HashMap<String, usize>, &'static str> {
    // We should never be in a state where depth = 0 and prev_op is Some, or
    // where prev_op is None and depth != 0
    assert_eq!(prev_op.is_some(), cur_depth.is_some());

    let mut unique_values: HashMap<String, usize> = unique_values.unwrap_or_default();

    // Base case, return an empty HashSet when cur_depth = max_depth
    if let Some(max_depth) = max_depth
        && let Some(cur_depth) = cur_depth
        && cur_depth == max_depth
    {
        return Ok(unique_values);
    }

    // track ops to recurse for, so we do a BFS instead of a DFS, to take
    // advantage of our pruning
    let mut ops_to_recurse_for: Vec<MicrowaveOp> = Vec::new();

    // Filter out ops that would be a no-op, then recurse for each, and
    // extend the unique_values set with the resulting values
    for op in ops
        .iter()
        .filter(|op| !op.is_noop(prev_op.as_ref(), &cur_value.unwrap_or("0")))
    {
        // Execute the current op and add the resulting value to the hashset
        let value_after_exec: String = op
            .execute(cur_value.unwrap_or("0"))
            .or(Err("Failed to execute op!"))?;

        // If the value is more than 4 digits long, it's a no-op, so don't
        // add anything or recurse
        if let Some(max_value_len) = max_value_len
            && value_after_exec.len() > max_value_len
        {
            continue;
        }

        // If this state has already been encountered, and we've encountered
        // this state at a deeper recursion depth than before, don't recurse
        if let Some(prev_min_depth) = unique_values.get_mut(&value_after_exec)
            && cur_depth.unwrap_or(0) > *prev_min_depth
        {
            continue;
        }

        // insert the new, shallower depth
        unique_values.insert(value_after_exec.clone(), cur_depth.unwrap_or(0));

        // add this op to the recurse list
        ops_to_recurse_for.push(op.clone());
    }

    for op in ops_to_recurse_for {
        // Execute the current op and add the resulting value to the hashset
        let value_after_exec: String = op
            .execute(cur_value.unwrap_or("0"))
            .or(Err("Failed to execute op!"))?;

        // If the value is more than 4 digits long, it's a no-op, so don't
        // add anything or recurse
        if let Some(max_value_len) = max_value_len
            && value_after_exec.len() > max_value_len
        {
            continue;
        }

        // Recurse, using the new value after executing the current op
        unique_values = unique_values_for_ops(
            ops,
            max_depth,
            Some(&value_after_exec),
            Some(op.clone()),
            Some(cur_depth.unwrap_or(0) + 1),
            max_value_len,
            Some(unique_values),
        )?;
    }

    // Return the located set of unique values
    Ok(unique_values)
}

fn main() {
    // read fine contents to a string
    let mut input_file = File::open("./input").expect("");
    let mut input_contents: String = String::new();
    input_file
        .read_to_string(&mut input_contents)
        .expect("Failed to read input file to string!");

    let ops: Vec<MicrowaveOp> = input_contents
        .trim()
        .split(" ")
        .map(|op_str| MicrowaveOp::try_from(op_str).unwrap())
        .collect();

    // Calculate all possible intermediate states for the value with a max depth of 3
    let possible_vals = unique_values_for_ops(&ops, Some(3), None, None, None, None, None).unwrap();
    let answer_one: usize = possible_vals
        .keys()
        .map(|val_str| val_str.parse::<usize>().unwrap())
        .sum();

    println!("Answer one: {}", answer_one);

    // Calculate all possible intermediate states for the value with a max value length of 4
    let possible_vals = unique_values_for_ops(&ops, None, None, None, None, Some(4), None).unwrap();
    let answer_two: usize = possible_vals
        .keys()
        .map(|val_str| val_str.parse::<usize>().unwrap())
        .sum();

    println!("Answer two: {}", answer_two);
}
