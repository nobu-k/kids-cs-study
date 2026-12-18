//: include ../shared/settings.rs

//: provided HashMap, VecDeque (a queue as in the topic Queue), types Position and Maze
use std::collections::{HashMap, VecDeque};

/// A row and a column, both counted from 0.
type Position = (usize, usize);

/// The rows of the map, from top to bottom.
type Maze = Vec<Vec<char>>;

//: sections
