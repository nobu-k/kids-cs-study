//: include ../shared/settings.rs

//: show
/// 0 or 1: a wire without or with voltage.
type Bit = u8;

/// The only part that is provided: 0 if both inputs are 1, and 1 otherwise.
fn nand(a: Bit, b: Bit) -> Bit {
    if a == 1 && b == 1 { 0 } else { 1 }
}

//: sections
