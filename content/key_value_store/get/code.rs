/// Returns the value of a key. The newest table comes first.
fn get<'a>(tables: &[BTreeMap<&str, Option<&'a str>>], key: &str) -> Option<&'a str> {
    //: begin
    for table in tables {
        if let Some(value) = table.get(key) {
            return *value;
        }
    }
    None
    //: end
}
