# Functions used by the tests.
def graph_with(neighbors: list[list[int]]) -> Graph:
    """Creates a graph from the list of neighbors of each node."""
    graph = Graph(len(neighbors))
    graph._neighbors = [list(targets) for targets in neighbors]
    return graph


def sample() -> Graph:
    """Creates the graph from the description of add_edge."""
    return graph_with([[1, 2], [3, 4], [4], [], [3]])


def sorted_neighbors(graph: Graph) -> list[list[int]]:
    """Returns the neighbors of each node in ascending order."""
    return [sorted(targets) for targets in graph._neighbors]
