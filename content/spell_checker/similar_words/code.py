def similar_words(word: str, root: Node, limit: int) -> list[tuple[int, str]]:
    """Returns the pairs (distance, word) of all words with a distance of at most `limit`."""
    found = []
    visit(root, "", list(range(len(word) + 1)), word, limit, found)
    return found


def visit(
    node: Node,
    letters: str,
    row: list[int],
    word: str,
    limit: int,
    found: list[tuple[int, str]],
) -> None:
    """Adds the similar words at `node` and below it to `found`. `row` belongs to `letters`."""
    #: begin
    if node.is_word and row[-1] <= limit:
        found.append((row[-1], letters))
    if min(row) <= limit:
        for letter, child in sorted(node.children.items()):
            visit(child, letters + letter, next_row(row, letter, word), word, limit, found)
    #: end
