TEXT = """It was the best of times, it was the worst of times, it was the age of wisdom,
it was the age of foolishness, it was the epoch of belief, it was the epoch of
incredulity, it was the season of Light, it was the season of Darkness."""


def test_how_much_smaller():
    import sys

    # You can paste your own text into the standard input.
    text = sys.stdin.read()
    text = text if len(set(text)) > 1 else TEXT
    bits, tree = compress(text)
    counts, codes = count_letters(text), letter_codes(tree)
    for letter in sorted(counts, key=lambda letter: counts[letter], reverse=True)[:8]:
        print(f"      {letter!r:<6} {counts[letter]:>7} times   {codes[letter]}")
    before = 8 * len(text.encode())
    print(f"      before: {before} bits, after: {len(bits)} bits, {100 * len(bits) / before:.0f} % of the original")
    check_equal("Is the decoded text the same?", decode(bits, tree) == text, True)


def test_the_number_of_bits():
    bits, tree = compress("aaaabbc")
    check_equal("the number of bits of compress('aaaabbc')", len(bits), 10)
    check_equal("the decoded text", decode(bits, tree), "aaaabbc")


def test_equally_frequent_letters():
    bits, _ = compress("abcdefgh")
    check_equal("the number of bits of compress('abcdefgh')", len(bits), 24)
