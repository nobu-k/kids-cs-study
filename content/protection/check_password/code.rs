/// Returns whether the password belongs to the stored pair (salt, hash).
fn check_password(stored: (&str, u64), password: &str) -> bool {
    //: begin
    let (salt, expected) = stored;
    digest(&format!("{salt}{password}")) == expected
    //: end
}
