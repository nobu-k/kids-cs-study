/// Returns pairs of positions with equal keys. A customer is there only once.
fn merge_join(customers: &[u32], orders: &[u32]) -> Vec<(usize, usize)> {
    let mut pairs = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < customers.len() && j < orders.len() {
        //: bug
        // TODO: compare both keys
        break;
        //: begin
        if customers[i] == orders[j] {
            pairs.push((i, j));
            j += 1;
        } else if customers[i] < orders[j] {
            i += 1;
        } else {
            j += 1;
        }
        //: end
    }
    pairs
}
