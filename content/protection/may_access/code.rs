/// Returns whether a user with these groups may use the file in this way.
fn may_access(file: (u32, &str, &str), user: &str, groups: &[&str], wish: u32) -> bool {
    let (mode, owner, group) = file;
    //: begin
    let rights = if user == owner {
        mode >> 6
    } else if groups.contains(&group) {
        mode >> 3
    } else {
        mode
    };
    rights & wish != 0
    //: end
}
