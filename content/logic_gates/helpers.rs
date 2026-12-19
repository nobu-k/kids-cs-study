/// Checks a gate with two inputs for 00, 01, 10 and 11.
#[track_caller]
fn check_gate(name: &str, gate: fn(Bit, Bit) -> Bit, expected: [Bit; 4]) {
    for (number, bit) in (0..).zip(expected) {
        let (a, b) = (number / 2, number % 2);
        check_equal(&format!("{name}({a}, {b})"), gate(a, b), bit);
    }
}
