There is nothing to write in this section. Press **Run**. The program compresses a text with your
functions, decodes it again, and shows how much room it saves.

### Experiments

Open **Standard input** below the code and paste a longer text, for example a newspaper article. The
program uses it instead of the built-in text.

1. Which letters get the shortest codes? What about the space?
2. Compare texts in different languages. Are the codes different?
3. Try `aaaaaaaaab`, and then a text in which all letters are equally frequent, like `abcdefgh`.
   When does compression help the most, and when does it hardly help?

### What is missing

To decode the text, the receiver needs the tree as well. So a real file contains the tree or the
counts, too. For a short text, they can be larger than what you save. That is why compressing tiny
files can make them larger.

Programs like zip do even more: they first replace whole words that occur again by a reference to
their first occurrence, and then use Huffman's method for the result.
