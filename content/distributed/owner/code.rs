/// Returns the place of the computer that stores what belongs to this place.
fn owner(computers: &[u32], place: u32) -> u32 {
    //: begin
    let next = computers.iter().find(|&&computer| computer >= place);
    *next.unwrap_or(&computers[0])
    //: end
}
