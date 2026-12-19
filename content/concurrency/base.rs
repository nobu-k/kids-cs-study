//: include ../shared/settings.rs

//: provided BTreeMap
use std::collections::BTreeMap;

//: baseline STEPS: what each thread does
/// Each thread adds 1 to a shared counter. For a processor, these are three steps.
const STEPS: [&str; 3] = ["read", "add", "write"];

//: sections
