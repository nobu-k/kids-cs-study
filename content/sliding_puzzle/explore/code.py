def explore(start):
    """Searches the shortest way from `start` to GOAL.

    Returns a dict with the previous board for each board that was found. For
    `start`, it is None.
    """
    previous = {start: None}
    moves = {start: 0}
    heap = MinHeap()
    heap.push((estimate(start), start))
    #: begin
    while len(heap) > 0:
        _, board = heap.pop()
        if board == GOAL:
            break
        for neighbor in next_boards(board):
            if improve(neighbor, board, moves, previous):
                heap.push((moves[neighbor] + estimate(neighbor), neighbor))
    return previous
    #: end
