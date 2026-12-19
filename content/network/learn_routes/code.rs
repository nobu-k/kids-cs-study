/// The distance to each place.
type Distances = BTreeMap<&'static str, u32>;

/// Improves `known` with the distances of a neighbor. Returns whether it has changed.
fn learn_routes(known: &mut Distances, heard: &Distances, cost: u32) -> bool {
    //: begin
    let mut changed = false;
    for (place, distance) in heard {
        let better = cost + distance;
        if known.get(place).is_none_or(|&old| better < old) {
            known.insert(place, better);
            changed = true;
        }
    }
    changed
    //: end
}
