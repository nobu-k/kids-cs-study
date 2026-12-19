/// Returns a pattern with at most five living cells.
fn small_start() -> [&'static str; 3] {
    //: bug
    [
        "###", //
        ".#.", //
        "...",
    ]
    //: begin
    [
        ".##", //
        "##.", //
        ".#.",
    ]
    //: end
}
