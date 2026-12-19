//: include ../shared/settings.rs

//: baseline Example { x, y, label }
/// A point with its answer, e.g. the size and the weight of an animal, and what it is.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Example {
    x: f64,
    y: f64,
    label: char,
}

//: sections
