/// Returns how many rooms are necessary for the meetings, pairs of start and end.
fn rooms_needed(meetings: &[(u32, u32)]) -> usize {
    //: begin
    let mut meetings = meetings.to_vec();
    meetings.sort_unstable();
    // When the meetings in the rooms end.
    let mut ends = BinaryHeap::new();
    for (start, end) in meetings {
        if ends.peek().is_some_and(|&Reverse(first)| first <= start) {
            ends.pop();
        }
        ends.push(Reverse(end));
    }
    ends.len()
    //: end
}
