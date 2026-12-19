/// Returns the smallest number that makes the fingerprint divisible by `difficulty`.
fn mine(before: u64, text: &str, difficulty: u64) -> u64 {
    //: begin
    let mut number = 0;
    while link(before, &format!("{text} {number}")) % difficulty != 0 {
        number += 1;
    }
    number
    //: end
}
