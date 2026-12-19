//: baseline The tree of a program: Expression and Statement
use std::collections::{HashMap, VecDeque};

/// The texts are parts of the program, which exists all the time.
type Text = &'static str;

/// Something that has a value.
#[derive(Debug, Clone, PartialEq)]
enum Expression {
    /// 12
    Number(i64),
    /// x
    Name(Text),
    /// x + 1, with the operators + - * / % < > ==
    Operation(Box<Expression>, Text, Box<Expression>),
    /// square(x)
    Call(Text, Vec<Expression>),
}

/// Something that the program does.
#[derive(Debug, Clone, PartialEq)]
enum Statement {
    /// x = 12
    Set(Text, Expression),
    /// print x
    Print(Expression),
    /// if x > 0 { ... } else { ... }
    If(Expression, Block, Block),
    /// while x > 0 { ... }
    While(Expression, Block),
    /// function square(x) { result = x * x }
    Function(Text, Vec<Text>, Block),
}

type Block = Vec<Statement>;

//: provided apply(operator, left, right), which calculates 2 + 3 or 2 < 3 (1 is true, 0 is false)
fn apply(operator: Text, left: i64, right: i64) -> i64 {
    match operator {
        "+" => left + right,
        "-" => left - right,
        "*" => left * right,
        "/" => left / right,
        "%" => left % right,
        "<" => (left < right) as i64,
        ">" => (left > right) as i64,
        "==" => (left == right) as i64,
        _ => panic!("unknown operator {operator}"),
    }
}

//: provided parse(text), which turns a program into its tree, like in the calculator
type Words = VecDeque<Text>;

const OPERATORS: [&[&str]; 3] = [&["<", ">", "=="], &["+", "-"], &["*", "/", "%"]];

/// Returns the statements of a program.
fn parse(text: Text) -> Block {
    let mut words = Words::new();
    let mut rest = text.trim_start();
    while let Some(first) = rest.chars().next() {
        let is_part = |c: char| c.is_alphanumeric() || c == '_';
        let length = if rest.starts_with("==") {
            2
        } else if is_part(first) {
            rest.find(|c| !is_part(c)).unwrap_or(rest.len())
        } else {
            first.len_utf8()
        };
        words.push_back(&rest[..length]);
        rest = rest[length..].trim_start();
    }
    parse_block(&mut words)
}

fn parse_block(words: &mut Words) -> Block {
    let mut result = Vec::new();
    while !words.is_empty() && words[0] != "}" {
        result.push(parse_statement(words));
    }
    words.pop_front();
    result
}

fn parse_braces(words: &mut Words) -> Block {
    expect(words, "{");
    parse_block(words)
}

fn parse_statement(words: &mut Words) -> Statement {
    let first = next_word(words);
    match first {
        "print" => Statement::Print(parse_expression(words, 0)),
        "if" => {
            let condition = parse_expression(words, 0);
            let then = parse_braces(words);
            let mut otherwise = Vec::new();
            if words.front() == Some(&"else") {
                words.pop_front();
                otherwise = parse_braces(words);
            }
            Statement::If(condition, then, otherwise)
        }
        "while" => Statement::While(parse_expression(words, 0), parse_braces(words)),
        "function" => {
            let name = next_word(words);
            expect(words, "(");
            let mut parameters = Vec::new();
            loop {
                match next_word(words) {
                    ")" => break,
                    "," => {}
                    parameter => parameters.push(parameter),
                }
            }
            Statement::Function(name, parameters, parse_braces(words))
        }
        name => {
            expect(words, "=");
            Statement::Set(name, parse_expression(words, 0))
        }
    }
}

fn parse_expression(words: &mut Words, level: usize) -> Expression {
    if level == OPERATORS.len() {
        return parse_value(words);
    }
    let mut result = parse_expression(words, level + 1);
    while !words.is_empty() && OPERATORS[level].contains(&words[0]) {
        let operator = next_word(words);
        let right = parse_expression(words, level + 1);
        result = Expression::Operation(Box::new(result), operator, Box::new(right));
    }
    result
}

fn parse_value(words: &mut Words) -> Expression {
    let word = next_word(words);
    if word == "(" {
        let result = parse_expression(words, 0);
        expect(words, ")");
        return result;
    }
    if let Ok(value) = word.parse() {
        return Expression::Number(value);
    }
    if words.front() != Some(&"(") {
        return Expression::Name(word);
    }
    words.pop_front();
    let mut arguments = Vec::new();
    while !words.is_empty() && words[0] != ")" {
        arguments.push(parse_expression(words, 0));
        if words.front() == Some(&",") {
            words.pop_front();
        }
    }
    words.pop_front();
    Expression::Call(word, arguments)
}

fn next_word(words: &mut Words) -> Text {
    words.pop_front().expect("the program ends too early")
}

fn expect(words: &mut Words, expected: Text) {
    let word = next_word(words);
    assert_eq!(word, expected, "a part of the program is missing");
}

