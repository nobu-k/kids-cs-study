//: include ../shared/settings.rs

//: baseline Process: a program and everything that the kernel knows about it
#[derive(Debug, Clone, Copy, PartialEq)]
enum Instruction {
    /// Adds a number to the value.
    Add(i64),
    /// Goes to another instruction, if the value is not 0.
    Jump(usize),
    /// Asks the kernel to do something.
    Call(Call),
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Call {
    Print,
    Sleep(u64),
    Exit,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum State {
    Ready,
    Sleeping { wake_at: u64 },
    Ended,
}

#[derive(Debug, Clone, PartialEq)]
struct Process {
    program: Vec<Instruction>,
    /// The index of the next instruction.
    position: usize,
    /// The only register of the processor.
    value: i64,
    state: State,
}

impl Process {
    fn new(program: &[Instruction]) -> Self {
        Process { program: program.to_vec(), position: 0, value: 0, state: State::Ready }
    }
}

use Instruction::{Add, Jump};

//: sections
