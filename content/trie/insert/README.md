When you type "th" on a phone, it suggests "the", "that" and "this". To do that after each letter
that you type, it has to find all words with a certain beginning very fast. A hash map cannot help:
it only finds complete keys.

A **trie** stores words letter by letter. The name comes from re*trie*val, and many people pronounce
it like "try".

### Model

The trie is a tree. To find a word, start at the root and follow its letters. Words that begin alike
share a part of the way:

```text
words: in, tea, ten, to

       root
       /  \
      i    t
      |   / \
      n* e   o*        * marks the end of a word
        / \
       a*  n*
```

Each node has a dictionary with its children: the next node for each letter that can follow. The
mark is necessary, because not every node is the end of a word: "te" is in the tree, but it is not
one of the words.

### Your task

Write `insert`. Start at the root. For each letter, go to the child for this letter, and create it
if it does not exist. At the end of the word, mark the node.
