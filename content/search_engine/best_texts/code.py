def best_texts(scores: list[int], count: int) -> list[int]:
    """Returns the numbers of the texts with the greatest scores, best first."""
    #: begin
    found = [number for number, score in enumerate(scores) if score > 0]
    found.sort(key=lambda number: (-scores[number], number))
    return found[:count]
    #: end
