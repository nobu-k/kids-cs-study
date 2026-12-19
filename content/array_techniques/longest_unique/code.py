def longest_unique(songs: list[int]) -> int:
    """Returns the length of the longest part of the list without a repetition."""
    #: begin
    window = set()
    start = 0
    longest = 0
    for end, song in enumerate(songs):
        while song in window:
            window.remove(songs[start])
            start += 1
        window.add(song)
        longest = max(longest, end - start + 1)
    return longest
    #: end
