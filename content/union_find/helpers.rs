/// Finds the root in a simple way, to compare with.
fn root_of(parents: &[usize], element: usize) -> usize {
    parents.iter().fold(element, |element, _| parents[element])
}

/// Returns the groups, in the order of their smallest elements.
fn groups_of(parents: &[usize]) -> Vec<Vec<usize>> {
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for element in 0..parents.len() {
        let root = root_of(parents, element);
        match groups
            .iter_mut()
            .find(|group| root_of(parents, group[0]) == root)
        {
            Some(group) => group.push(element),
            None => groups.push(vec![element]),
        }
    }
    groups
}
