/// Returns the cells on the way from the start to `goal`, or `None` if `goal` has
/// not been found. `previous` has the cell before each cell, and `None` for the
/// start.
fn walk_back(
    previous: &HashMap<Position, Option<Position>>,
    goal: Position,
) -> Option<Vec<Position>> {
    //: begin
    let mut path = vec![goal];
    let mut cell = *previous.get(&goal)?;
    while let Some(position) = cell {
        path.push(position);
        cell = previous[&position];
    }
    path.reverse();
    Some(path)
    //: end
}
