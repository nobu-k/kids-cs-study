def suggest(word: str, root: Node, ranks: dict[str, int]) -> list[str]:
    """Returns the three best words for a wrong `word`. `ranks` contains the rank of each word."""
    #: begin
    similar = similar_words(word, root, 2)
    similar.sort(key=lambda pair: (pair[0], ranks[pair[1]]))
    return [suggestion for _, suggestion in similar[:3]]
    #: end
