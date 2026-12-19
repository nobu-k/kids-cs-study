#: include ../shared/min_heap.py


#: baseline Edge: target and weight
class Edge:
    """An edge that leads to the node `target`."""

    def __init__(self, target: int, weight: int) -> None:
        self.target = target
        # What it costs to use this edge, e.g. the length of a road.
        self.weight = weight


#: show
class Graph:
    """Nodes, numbered from 0, and edges that have a weight."""

    #: baseline Field _edges, constructor, len(g), add_edge(source, target, weight)
    def __init__(self, node_count: int) -> None:
        """Creates a graph with the given number of nodes and without edges."""
        # For each node, a list of the edges that begin there.
        self._edges: list[list[Edge]] = [[] for _ in range(node_count)]

    def __len__(self) -> int:
        """`len(g)`: returns the number of nodes."""
        return len(self._edges)

    def add_edge(self, source: int, target: int, weight: int) -> None:
        """Adds an edge that leads from `source` to `target`."""
        self._edges[source].append(Edge(target, weight))

    #: sections
