/// Returns how many translations are not in the cache.
fn count_misses(pages: &[usize], slots: usize) -> usize {
    let mut cache = vec![None; slots];
    let mut misses = 0;
    //: bug
    // TODO: go through the pages
    cache[0] = Some(0);
    //: begin
    for &page in pages {
        let slot = page % slots;
        if cache[slot] != Some(page) {
            cache[slot] = Some(page);
            misses += 1;
        }
    }
    //: end
    misses
}
