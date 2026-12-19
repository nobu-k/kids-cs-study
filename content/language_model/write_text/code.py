def write_text(counts: dict[str, dict[str, int]], word: str, numbers: list[int]) -> str:
    """Returns a text that begins with `word`, with one more word for each number."""
    text = [word]
    for number in numbers:
        #: begin
        followers = sorted(counts[text[-1]].items())
        total = sum(count for _, count in followers)
        text.append(choose(followers, number % total))
        #: end
    return " ".join(text)
