//: include ../shared/settings.rs

//: provided HashMap, HashSet and VecDeque
use std::collections::{HashMap, HashSet, VecDeque};

/// A free part of the memory: the first address and the size.
type Hole = (usize, usize);

//: sections
