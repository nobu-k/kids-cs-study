/// Creates a graph with four edges for each node. All weights are positive.
fn make_graph(count: usize) -> Graph {
    let mut graph = Graph::new(count);
    let numbers = random_numbers(8 * count);
    for i in 0..4 * count {
        let target = numbers[2 * i] as usize % count;
        graph.add_edge(i % count, target, 1 + numbers[2 * i + 1] % 100);
    }
    graph
}

fn with_dijkstra(count: usize) -> std::time::Duration {
    let graph = make_graph(count);
    time_of(|| graph.dijkstra(0))
}

fn with_bellman_ford(count: usize) -> std::time::Duration {
    let graph = make_graph(count);
    time_of(|| graph.bellman_ford(0))
}

fn measure_all() {
    measure(
        "Graphs with n nodes and 4n edges",
        "n",
        &[100, 250, 500, 1000, 1500, 2000],
        &[
            ("dijkstra", with_dijkstra),
            ("bellman_ford", with_bellman_ford),
        ],
    );
}
