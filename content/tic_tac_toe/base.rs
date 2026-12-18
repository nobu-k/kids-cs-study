//: include ../shared/settings.rs

//: provided HashMap from the standard library
use std::collections::HashMap;

//: baseline Type Board; LINES, the cells of each line
/// The nine cells, row after row: 'X', 'O', or '.' for an empty cell.
type Board = [char; 9];

/// The cells of the rows, the columns and the diagonals.
const LINES: [[usize; 3]; 8] = [
    [0, 1, 2],
    [3, 4, 5],
    [6, 7, 8],
    [0, 3, 6],
    [1, 4, 7],
    [2, 5, 8],
    [0, 4, 8],
    [2, 4, 6],
];

//: sections
