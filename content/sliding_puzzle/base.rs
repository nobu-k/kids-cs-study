//: include ../shared/settings.rs

//: provided HashMap from the standard library
use std::collections::HashMap;

//: include ../shared/min_heap.rs

//: baseline Type Board; GOAL, the solved board
/// The rows of the board, one after the other. The 0 is the gap.
type Board = [u8; 9];

/// The solved board.
const GOAL: Board = [1, 2, 3, 4, 5, 6, 7, 8, 0];

//: sections
