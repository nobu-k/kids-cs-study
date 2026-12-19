/// Returns all orders of `a` steps of thread 0 and `b` steps of thread 1.
fn all_orders(a: usize, b: usize) -> Vec<Vec<usize>> {
    //: begin
    if a == 0 && b == 0 {
        return vec![vec![]];
    }
    let mut result = Vec::new();
    if a > 0 {
        result.extend(all_orders(a - 1, b).iter().map(|rest| [&[0], &rest[..]].concat()));
    }
    if b > 0 {
        result.extend(all_orders(a, b - 1).iter().map(|rest| [&[1], &rest[..]].concat()));
    }
    result
    //: end
}
