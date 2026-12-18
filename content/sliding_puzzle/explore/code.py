def explore(start):
    """Searches the shortest way from `start` to GOAL.

    Returns a dict with the previous board for each board that was found. For
    `start`, it is None.
    """
    #: begin
    previous = {start: None}
    moves = {start: 0}
    heap = MinHeap()
    heap.push((estimate(start), start))
    while len(heap) > 0:
        _, board = heap.pop()
        if board == GOAL:
            break
        for neighbor in next_boards(board):
            count = moves[board] + 1
            if neighbor not in moves or count < moves[neighbor]:
                moves[neighbor] = count
                previous[neighbor] = board
                heap.push((count + estimate(neighbor), neighbor))
    return previous
    #: end
