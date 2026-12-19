/// Returns whether all programs (holds, needs) can finish in some order.
fn is_safe(free: u32, programs: &[(u32, u32)]) -> bool {
    let mut free = free;
    let mut programs = programs.to_vec();
    //: bug
    // TODO: write your code here
    //: begin
    while !programs.is_empty() {
        let Some(i) = programs.iter().position(|(_, needs)| *needs <= free) else {
            return false;
        };
        free += programs.remove(i).0;
    }
    //: end
    true
}
