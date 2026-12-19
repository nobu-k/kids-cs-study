/// Returns where a packet to this address is sent next.
fn next_hop<'a>(table: &[(&str, &'a str)], address: &str) -> &'a str {
    //: begin
    let fitting = table.iter().filter(|(start, _)| address.starts_with(start));
    fitting.max_by_key(|(start, _)| start.len()).unwrap().1
    //: end
}
