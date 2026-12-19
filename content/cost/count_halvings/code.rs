/// Returns how many times n can be halved, rounding down, until it is 1.
fn count_halvings(mut n: u64) -> u32 {
    //: begin
    let mut count = 0;
    while n > 1 {
        n /= 2;
        count += 1;
    }
    count
    //: end
}
