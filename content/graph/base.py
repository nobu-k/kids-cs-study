#: show
class Graph:
    """Nodes, numbered from 0, and edges that lead from one node to another."""

    #: baseline Field _neighbors, constructor, len(g)
    def __init__(self, node_count):
        """Creates a graph with the given number of nodes and without edges."""
        # For each node, a list of the nodes to which its edges lead.
        self._neighbors = [[] for _ in range(node_count)]

    def __len__(self):
        """`len(g)`: returns the number of nodes."""
        return len(self._neighbors)

    #: sections
