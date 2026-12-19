WORDS = """
cold cord card ward warm word wood good gold bold bald ball
call cell tell tall tale sale salt halt hate late lane line
fine find mind mine wine wind wild mild mile male made fade
face race rice nice dice dime time tame game gate warp harp
hard hare care core corn born barn bark dark dart cart echo
""".split()


def index_of(words: list[str]) -> Index:
    """Creates an index for the tests."""
    index = {}
    for word in words:
        for i in range(len(word)):
            index.setdefault(word[:i] + "_" + word[i + 1 :], []).append(word)
    return index
