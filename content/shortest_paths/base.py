#: provided MinHeap: push(item), pop(), len(heap), as in the topic Binary heap
import heapq


class MinHeap:
    """Hands out the smallest item first."""

    def __init__(self):
        self._items = []

    def __len__(self):
        return len(self._items)

    def push(self, item):
        """Adds `item`."""
        heapq.heappush(self._items, item)

    def pop(self):
        """Removes the smallest item and returns it."""
        return heapq.heappop(self._items)


#: baseline Edge: target and weight
class Edge:
    """An edge that leads to the node `target`."""

    def __init__(self, target, weight):
        self.target = target
        # What it costs to use this edge, e.g. the length of a road.
        self.weight = weight


#: show
class Graph:
    """Nodes, numbered from 0, and edges that have a weight."""

    #: baseline Field _edges, constructor, len(g), add_edge(source, target, weight)
    def __init__(self, node_count):
        """Creates a graph with the given number of nodes and without edges."""
        # For each node, a list of the edges that begin there.
        self._edges = [[] for _ in range(node_count)]

    def __len__(self):
        """`len(g)`: returns the number of nodes."""
        return len(self._edges)

    def add_edge(self, source, target, weight):
        """Adds an edge that leads from `source` to `target`."""
        self._edges[source].append(Edge(target, weight))

    #: sections
