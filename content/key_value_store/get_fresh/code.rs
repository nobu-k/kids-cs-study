/// Returns the value of a key, if it has not expired yet.
fn get_fresh<'a>(entries: &BTreeMap<&str, (&'a str, u64)>, key: &str, now: u64) -> Option<&'a str> {
    //: begin
    let (value, expires) = entries.get(key)?;
    if now < *expires { Some(value) } else { None }
    //: end
}
