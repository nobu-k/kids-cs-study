//: include ../shared/settings.rs

//: baseline HashMap, VecDeque, Expression: a Number, a Name, or an Operation
use std::collections::{HashMap, VecDeque};

#[derive(Debug, Clone, PartialEq)]
enum Expression {
    /// A number like 12 or 3.5.
    Number(f64),
    /// The name of a variable.
    Name(String),
    /// Two expressions with an operator between them: +, -, * or /.
    Operation(Box<Expression>, char, Box<Expression>),
}

//: sections
