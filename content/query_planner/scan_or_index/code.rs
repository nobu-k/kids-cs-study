/// Returns the cheaper way to find the rows: "index" or "scan".
fn scan_or_index(matches: u64, pages: u64) -> &'static str {
    //: begin
    if matches < pages { "index" } else { "scan" }
    //: end
}
