import sys

TEXT = """It was the best of times, it was the worst of times, it was the age of wisdom,
it was the age of foolishness, it was the epoch of belief, it was the epoch of
incredulity, it was the season of Light, it was the season of Darkness."""

text = sys.stdin.read() or TEXT
counts = count_letters(text)
if len(counts) < 2:
    sys.exit("Please use a text with at least two different letters.")
tree = build_tree(counts)
codes = letter_codes(tree)
bits = encode(text, codes)

print("letter   count   code")
for letter in sorted(counts, key=counts.get, reverse=True):
    print(f"{letter!r:<6} {counts[letter]:>7}   {codes[letter]}")

print()
print(f"before: {8 * len(text.encode())} bits")
print(f"after:  {len(bits)} bits, {100 * len(bits) / (8 * len(text.encode())):.0f} % of the original")
print("decoded correctly:", decode(bits, tree) == text)
