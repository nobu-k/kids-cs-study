/// Returns the message, or `None` if a packet is missing.
fn join_packets(packets: &[(usize, &str)], count: usize) -> Option<String> {
    //: begin
    let parts: HashMap<usize, &str> = packets.iter().copied().collect();
    (0..count)
        .map(|number| parts.get(&number).copied())
        .collect()
    //: end
}
