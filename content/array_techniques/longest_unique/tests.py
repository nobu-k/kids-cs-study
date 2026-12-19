def check(songs: list[int], expected: int) -> None:
    check_equal(f"longest_unique({songs})", longest_unique(songs), expected)


def test_all_different():
    check([4, 2, 9], 3)


def test_one_repetition():
    check([1, 2, 3, 1, 4], 4)


def test_the_longest_part_is_at_the_end():
    check([1, 2, 3, 3, 1, 2, 4, 5], 5)


def test_the_longest_part_is_at_the_beginning():
    check([1, 2, 3, 4, 4, 1], 4)


def test_always_the_same_song():
    check([5, 5, 5], 1)


def test_a_song_that_has_left_already():
    check([1, 2, 2, 1], 2)


def test_no_songs():
    check([], 0)


def test_many_songs():
    songs = [i % 5000 for i in range(12000)]
    check_fast("12000 songs", lambda: longest_unique(songs))
    check_equal("the longest part, if the same 5000 songs are repeated", longest_unique(songs), 5000)
