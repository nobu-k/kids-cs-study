type Data = BTreeMap<&'static str, i32>;

/// Undoes the changes: pairs of a key and its old value.
fn roll_back(data: &mut Data, changes: &[(&'static str, Option<i32>)]) {
    //: begin
    for &(key, old) in changes.iter().rev() {
        match old {
            Some(old) => data.insert(key, old),
            None => data.remove(key),
        };
    }
    //: end
}
