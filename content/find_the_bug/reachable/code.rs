use std::collections::VecDeque;

/// Returns the nodes that can be reached from `start`, the closest ones first.
fn reachable(neighbors: &[Vec<usize>], start: usize) -> Vec<usize> {
    //: bug
    let mut result = Vec::new();
    let mut visited = vec![false; neighbors.len()];
    let mut queue = VecDeque::from([start]);
    while let Some(node) = queue.pop_front() {
        visited[node] = true;
        result.push(node);
        for &neighbor in &neighbors[node] {
            if !visited[neighbor] {
                queue.push_back(neighbor);
            }
        }
    }
    result
    //: begin
    let mut result = Vec::new();
    let mut visited = vec![false; neighbors.len()];
    visited[start] = true;
    let mut queue = VecDeque::from([start]);
    while let Some(node) = queue.pop_front() {
        result.push(node);
        for &neighbor in &neighbors[node] {
            if !visited[neighbor] {
                visited[neighbor] = true;
                queue.push_back(neighbor);
            }
        }
    }
    result
    //: end
}
