# Functions used by the tests.
def graph_of(node_count: int, edges: list[tuple[int, int, int]]) -> Graph:
    """Creates a graph from edges of the form (source, target, weight)."""
    graph = Graph(node_count)
    for source, target, weight in edges:
        graph.add_edge(source, target, weight)
    return graph


def sample() -> Graph:
    """Creates the graph from the description of path_length."""
    return graph_of(4, [(0, 1, 4), (0, 2, 1), (2, 1, 2), (1, 3, 5), (2, 3, 8)])


def many_roads() -> Graph:
    """Creates a graph with 60 nodes, and edges with different weights."""
    edges = []
    for a in range(60):
        for step in (1, 7, 11, 23):
            edges.append((a, (a + step) % 60, 1 + (a * 31 + step * 17) % 50))
    return graph_of(60, edges)


def distances_by_trying(graph: Graph, start: int) -> list[int | None]:
    """Calculates the distances in a slow, but simple way, to compare with."""
    best = {start: 0}
    changed = True
    while changed:
        changed = False
        for source, edges in enumerate(graph._edges):
            for edge in edges:
                if source in best and best[source] + edge.weight < best.get(edge.target, 10**9):
                    best[edge.target] = best[source] + edge.weight
                    changed = True
    return [best.get(node) for node in range(len(graph))]
