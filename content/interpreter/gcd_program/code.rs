/// Returns a program that prints the greatest common divisor of a and b.
fn gcd_program() -> Text {
    //: begin
    "
    while b > 0 {
        rest = a % b
        a = b
        b = rest
    }
    print a
    "
    //: end
}
