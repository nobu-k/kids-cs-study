/// Returns the keys and values after all lines of the log.
fn load<'a>(lines: &[&'a str]) -> BTreeMap<&'a str, &'a str> {
    let mut memory = BTreeMap::new();
    //: bug
    // TODO: read line after line
    //: begin
    for line in lines {
        let words: Vec<&str> = line.split(' ').collect();
        if words[0] == "set" {
            memory.insert(words[1], words[2]);
        } else {
            memory.remove(words[1]);
        }
    }
    //: end
    memory
}
