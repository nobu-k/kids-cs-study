//: include ../shared/settings.rs

//: baseline The memory: which object refers to which others
use std::collections::{BTreeMap, BTreeSet};

/// The keys are the numbers of the objects, and the values are the objects that
/// they refer to. The roots are the objects that the variables refer to.
type Memory = BTreeMap<u32, Vec<u32>>;

//: sections
