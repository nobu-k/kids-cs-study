/// Returns the index of a computer for each container, or `None`.
fn place_containers(needs: &[u32], rooms: &[u32]) -> Vec<Option<usize>> {
    let mut rooms = rooms.to_vec();
    let mut places = Vec::new();
    //: bug
    // TODO: write your code here
    //: begin
    for need in needs {
        let place = rooms.iter().position(|room| room >= need);
        if let Some(i) = place {
            rooms[i] -= need;
        }
        places.push(place);
    }
    //: end
    places
}
