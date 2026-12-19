# Functions used by the tests.
def trie_of(words: list[str]) -> Trie:
    """Creates a trie without using the method insert."""
    trie = Trie()
    for word in words:
        node = trie._root
        for letter in word:
            node = node.children.setdefault(letter, Node())
        node.is_word = True
    return trie


def describe(node: Node, beginning: str = "") -> list[str]:
    """Returns the letters on the way to each node below `node`, with * after a word."""
    result = []
    for letter in sorted(node.children):
        child = node.children[letter]
        text = beginning + letter
        result.append(text + ("*" if child.is_word else ""))
        result += describe(child, text)
    return result
