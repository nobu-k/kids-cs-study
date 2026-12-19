#: provided words_of(text), Node and make_trie(words), as in the chapter Trie
def words_of(text: str) -> list[str]:
    """Returns the words of `text` in small letters, without spaces and punctuation."""
    letters = [letter if letter.isalpha() else " " for letter in text.lower()]
    return "".join(letters).split()


class Node:
    """The place in a trie that you reach with certain letters."""

    def __init__(self) -> None:
        self.children: dict[str, Node] = {}
        self.is_word = False


def make_trie(words: list[str]) -> Node:
    """Returns the root of a trie that contains `words`."""
    root = Node()
    for word in words:
        node = root
        for letter in word:
            node = node.children.setdefault(letter, Node())
        node.is_word = True
    return root


#: sections
