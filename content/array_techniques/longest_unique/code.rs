use std::collections::HashSet;

/// Returns the length of the longest part of the list without a repetition.
fn longest_unique(songs: &[u32]) -> usize {
    //: begin
    let mut window = HashSet::new();
    let mut start = 0;
    let mut longest = 0;
    for (end, &song) in songs.iter().enumerate() {
        while window.contains(&song) {
            window.remove(&songs[start]);
            start += 1;
        }
        window.insert(song);
        longest = longest.max(end - start + 1);
    }
    longest
    //: end
}
