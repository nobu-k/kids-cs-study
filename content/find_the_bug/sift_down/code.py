def sift_down(heap: list[int], i: int) -> None:
    """Moves the number at index `i` down until no child is smaller."""
    #: bug
    while True:
        left = 2 * i + 1
        right = 2 * i + 2
        if left < len(heap) and heap[left] < heap[i]:
            smallest = left
        elif right < len(heap) and heap[right] < heap[i]:
            smallest = right
        else:
            return
        heap[i], heap[smallest] = heap[smallest], heap[i]
        i = smallest
    #: begin
    while True:
        left = 2 * i + 1
        right = 2 * i + 2
        smallest = i
        if left < len(heap) and heap[left] < heap[smallest]:
            smallest = left
        if right < len(heap) and heap[right] < heap[smallest]:
            smallest = right
        if smallest == i:
            return
        heap[i], heap[smallest] = heap[smallest], heap[i]
        i = smallest
    #: end
