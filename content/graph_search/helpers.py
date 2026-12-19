# Functions used by the tests.
def directed(node_count: int, edges: list[tuple[int, int]]) -> Graph:
    """Creates a graph whose edges have a direction."""
    graph = Graph(node_count)
    for source, target in edges:
        graph.add_edge(source, target)
    return graph


def undirected(node_count: int, edges: list[tuple[int, int]]) -> Graph:
    """Creates a graph whose edges lead in both directions."""
    graph = Graph(node_count)
    for a, b in edges:
        graph.connect(a, b)
    return graph


def sample() -> Graph:
    """Creates the graph from the description of depth_first."""
    return directed(5, [(0, 1), (0, 2), (1, 3), (1, 4), (2, 4), (4, 3)])
