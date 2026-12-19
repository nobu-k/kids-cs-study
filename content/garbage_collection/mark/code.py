def mark(memory: Memory, roots: list[int]) -> set[int]:
    """Returns the set of all objects that can be reached from the roots."""
    #: begin
    marked = set()
    stack = list(roots)
    while stack:
        number = stack.pop()
        if number not in marked:
            marked.add(number)
            stack.extend(memory[number])
    return marked
    #: end
