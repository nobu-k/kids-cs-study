/// Returns the indexes of the blocks that may contain a value from `low` to `high`.
fn blocks_to_read(blocks: &[(i64, i64)], low: i64, high: i64) -> Vec<usize> {
    //: begin
    let may_fit = |&(smallest, largest): &(i64, i64)| smallest <= high && largest >= low;
    (0..blocks.len())
        .filter(|&index| may_fit(&blocks[index]))
        .collect()
    //: end
}
