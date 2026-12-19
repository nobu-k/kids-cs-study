def make_graph(count: int) -> Graph:
    """Creates a graph with four edges for each node. All weights are positive."""
    graph = Graph(count)
    numbers = random_numbers(8 * count)
    for i in range(4 * count):
        graph.add_edge(i % count, numbers[2 * i] % count, 1 + numbers[2 * i + 1] % 100)
    return graph


def with_dijkstra(count: int) -> float:
    graph = make_graph(count)
    return time_of(lambda: graph.dijkstra(0))


def with_bellman_ford(count: int) -> float:
    graph = make_graph(count)
    return time_of(lambda: graph.bellman_ford(0))


def measure_all() -> None:
    cases = {"dijkstra": with_dijkstra, "bellman_ford": with_bellman_ford}
    measure("Graphs with n nodes and 4n edges", "n", [25, 50, 100, 150, 200, 300], cases)
