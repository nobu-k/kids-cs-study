def test_a_chain():
    neighbors = [[1], [0, 2], [1]]
    check_equal(f"reachable({neighbors}, 0)", reachable(neighbors, 0), [0, 1, 2])


def test_a_diamond():
    neighbors = [[1, 2], [0, 3], [0, 3], [1, 2, 4], [3]]
    check_equal(f"reachable({neighbors}, 0)", reachable(neighbors, 0), [0, 1, 2, 3, 4])


def test_a_node_that_cannot_be_reached():
    neighbors = [[1], [0], []]
    check_equal(f"reachable({neighbors}, 0)", reachable(neighbors, 0), [0, 1])


def test_many_diamonds():
    neighbors = []
    for top in range(0, 36, 3):
        neighbors += [[top + 1, top + 2], [top + 3], [top + 3]]
    neighbors.append([])
    length = len(reachable(neighbors, 0))
    check_equal("the number of nodes in the result for a graph with 12 diamonds", length, 37)
