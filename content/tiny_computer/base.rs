//: include ../shared/settings.rs

//: baseline Computer: memory, value, position and output
use std::collections::HashMap;

/// The name of an instruction and a number, e.g. ("load", 3).
type Instruction<'a> = (&'a str, usize);

/// A processor with a single register, and its memory.
struct Computer {
    /// The address of a number is its index.
    memory: Vec<i64>,
    /// The register: the number that the processor is working with.
    value: i64,
    /// The index of the next instruction in the program.
    position: usize,
    /// Everything that the program has printed.
    output: Vec<i64>,
}

impl Computer {
    fn new(memory: &[i64]) -> Self {
        Computer {
            memory: memory.to_vec(),
            value: 0,
            position: 0,
            output: Vec::new(),
        }
    }
}

//: sections
