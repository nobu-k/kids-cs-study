/// Returns the requests in the order in which the arm reaches them.
fn serve_order(requests: &[u32], head: u32) -> Vec<u32> {
    //: begin
    let mut sorted = requests.to_vec();
    sorted.sort();
    let (below, above): (Vec<u32>, Vec<u32>) = sorted.iter().partition(|&&track| track < head);
    above.into_iter().chain(below.into_iter().rev()).collect()
    //: end
}
