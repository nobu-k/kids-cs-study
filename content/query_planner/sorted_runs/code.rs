/// Returns sorted pieces of the numbers, with at most `room` numbers each.
fn sorted_runs(numbers: &[i64], room: usize) -> Vec<Vec<i64>> {
    let mut runs = Vec::new();
    //: bug
    // TODO: sort piece after piece
    runs.push(Vec::new());
    //: begin
    for piece in numbers.chunks(room) {
        let mut run = piece.to_vec();
        run.sort();
        runs.push(run);
    }
    //: end
    runs
}
