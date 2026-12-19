//: include ../shared/settings.rs

//: provided Computer::new(&memory) with run(&program, limit): what you have built in the last chapter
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

    fn step(&mut self, program: &[Instruction]) -> bool {
        let (name, number) = program[self.position];
        self.position += 1;
        match name {
            "set" => self.value = number as i64,
            "load" => self.value = self.memory[number],
            "store" => self.memory[number] = self.value,
            "print" => self.output.push(self.value),
            "add" => self.value += self.memory[number],
            "subtract" => self.value -= self.memory[number],
            "jump" => self.position = number,
            "jump_if_zero" if self.value == 0 => self.position = number,
            "jump_if_zero" | "stop" => {}
            _ => panic!("unknown instruction {name:?}"),
        }
        name != "stop"
    }

    /// Runs the program. Returns false if it has not stopped after `limit` steps.
    fn run(&mut self, program: &[Instruction], limit: usize) -> bool {
        (0..limit).any(|_| !self.step(program))
    }
}

//: sections
