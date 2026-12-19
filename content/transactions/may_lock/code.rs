/// Returns whether the transaction may take a lock of this kind now.
fn may_lock(locks: &[(u32, &str)], transaction: u32, kind: &str) -> bool {
    //: begin
    let mut others = locks.iter().filter(|(owner, _)| *owner != transaction);
    if kind == "read" {
        others.all(|(_, held)| *held == "read")
    } else {
        others.next().is_none()
    }
    //: end
}
