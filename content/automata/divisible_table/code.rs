/// Returns the table of an automaton for binary numbers that are divisible by 3.
fn divisible_table() -> Table {
    //: begin
    HashMap::from([
        (("0", '0'), "0"),
        (("0", '1'), "1"),
        (("1", '0'), "2"),
        (("1", '1'), "0"),
        (("2", '0'), "1"),
        (("2", '1'), "2"),
    ])
    //: end
}
