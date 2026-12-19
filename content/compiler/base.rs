//: include ../shared/settings.rs

//: include ../shared/language.rs
//: baseline The instructions of the machine
#[derive(Debug, Clone, PartialEq)]
enum Instruction {
    /// Put a number on the stack.
    Push(i64),
    /// Take two values from the stack, and put the result on it.
    Calculate(Text),
    /// Put the value of a variable on the stack.
    Load(Text),
    /// Take a value from the stack, and store it in a variable.
    Store(Text),
    /// Take a value from the stack, and print it.
    Print,
    /// Skip the next instructions. A negative number goes back.
    Skip(isize),
    /// Take a value from the stack, and skip only if it is 0.
    SkipIfZero(isize),
}

type Code = Vec<Instruction>;

//: sections
