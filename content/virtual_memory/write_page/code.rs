/// Returns the tables after a process has written to one of its pages.
fn write_page(tables: &[Vec<u32>], process: usize, page: usize, free_frame: u32) -> Vec<Vec<u32>> {
    let mut tables = tables.to_vec();
    //: bug
    // TODO: write your code here
    //: begin
    let frame = tables[process][page];
    let users = tables
        .iter()
        .flatten()
        .filter(|&&other| other == frame)
        .count();
    if users > 1 {
        tables[process][page] = free_frame;
    }
    //: end
    tables
}
