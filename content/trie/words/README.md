A trie does not store the words themselves, only letters. To get the words back, visit all nodes and
remember the letters on the way to each of them.

### Algorithm

Use recursion. For a node that you reach with the letters `beginning`:

1. If it is marked, `beginning` is a word. Add it to the result.
2. Do the same for each child. Its letter is added to `beginning`.

If you go through the children in alphabetical order, the words come out sorted, as in a dictionary.
"tea" comes before "team", because step 1 is done before step 2.

### Your task

`words` is provided. It calls `collect` (`_collect` in Python) for the root, and this is the method
to write.
