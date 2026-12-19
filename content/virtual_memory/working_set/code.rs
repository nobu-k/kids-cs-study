/// Returns how many different pages are used within a window, at most.
fn working_set(pages: &[u32], window: usize) -> usize {
    //: begin
    let different = |part: &[u32]| part.iter().collect::<BTreeSet<_>>().len();
    let window = window.min(pages.len()).max(1);
    pages.windows(window).map(different).max().unwrap_or(0)
    //: end
}
