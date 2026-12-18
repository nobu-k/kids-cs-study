//: include ../shared/settings.rs

//: provided HashMap and VecDeque (a queue as in the topic Queue), type Index
use std::collections::{HashMap, VecDeque};

/// The words that match each pattern.
type Index = HashMap<String, Vec<String>>;

//: sections
