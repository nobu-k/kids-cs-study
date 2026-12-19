Each part is finished. Now a single function should do everything.

The receiver needs not only the bits, but also the **tree**: without it, the bits have no meaning. So return both.

### Your task

Write `compress`. The first test prints the codes and how much room you save.

### Experiments

Open **Standard input** below the code, and paste a longer text. The test uses it instead of its own one.

1. Which letters get the shortest codes? What about the space?
2. Compare texts in different languages.
3. Try `aaaaaaaaab`, and then `abcdefgh`.

### What is missing

A real file has to contain the tree, too. That is why compressing tiny files can make them larger. Programs like zip do even more: first, they replace words that occur again by a
reference to their first occurrence.
