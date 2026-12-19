//: include ../shared/settings.rs

//: baseline Step: what a transaction does
use std::collections::{BTreeMap, BTreeSet};

/// The number of the transaction, "read" or "write", and the item.
type Step<'a> = (u32, &'a str, &'a str);

//: sections
