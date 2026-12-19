//: include ../shared/settings.rs

//: baseline Table: columns and rows
use std::collections::BTreeMap;

/// Something in a table.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Value {
    Number(i64),
    Text(String),
}
use Value::{Number, Text};

/// Each row has a value for each column.
#[derive(Debug, Clone, PartialEq)]
struct Table {
    columns: Vec<String>,
    rows: Vec<Vec<Value>>,
}

//: provided text, table and is_word: small helpers
fn text(text: &str) -> Value {
    Text(text.to_string())
}

fn table(columns: &[&str], rows: Vec<Vec<Value>>) -> Table {
    let columns = columns.iter().map(|name| name.to_string()).collect();
    Table { columns, rows }
}

/// Returns whether the letter can be part of a name or a number.
fn is_word(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}

//: sections
