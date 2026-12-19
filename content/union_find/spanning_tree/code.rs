/// Returns the cheapest edges (price, a, b) that connect all nodes.
fn spanning_tree(node_count: usize, edges: &[(u32, usize, usize)]) -> Vec<(u32, usize, usize)> {
    //: begin
    let mut sorted_edges = edges.to_vec();
    sorted_edges.sort();
    let mut parents: Vec<usize> = (0..node_count).collect();
    let mut result = Vec::new();
    for (price, a, b) in sorted_edges {
        if union(&mut parents, a, b) {
            result.push((price, a, b));
        }
    }
    result
    //: end
}
