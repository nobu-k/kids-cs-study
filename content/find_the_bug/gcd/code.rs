/// Returns the largest number that divides both `a` and `b`.
fn gcd(mut a: u64, mut b: u64) -> u64 {
    //: bug
    while b != 0 {
        a = b;
        b = a % b;
    }
    a
    //: begin
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
    //: end
}
