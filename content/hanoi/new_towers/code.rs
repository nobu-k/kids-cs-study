/// Returns three towers. The first one has the disks `count`, ..., 2, 1.
fn new_towers(count: u32) -> Vec<Vec<u32>> {
    //: begin
    vec![(1..=count).rev().collect(), vec![], vec![]]
    //: end
}
