#: provided Import: deque, a ready-made queue
from collections import deque


#: show
class Graph:
    """Nodes, numbered from 0, and edges that lead from one node to another."""

    #: baseline As in the topic Graph: _neighbors, constructor, len(g), add_edge, connect
    def __init__(self, node_count: int) -> None:
        """Creates a graph with the given number of nodes and without edges."""
        # For each node, a list of the nodes to which its edges lead.
        self._neighbors: list[list[int]] = [[] for _ in range(node_count)]

    def __len__(self) -> int:
        """`len(g)`: returns the number of nodes."""
        return len(self._neighbors)

    def add_edge(self, source: int, target: int) -> None:
        """Adds an edge that leads from `source` to `target`."""
        self._neighbors[source].append(target)

    def connect(self, a: int, b: int) -> None:
        """Adds edges between `a` and `b` in both directions."""
        self.add_edge(a, b)
        self.add_edge(b, a)

    #: sections
