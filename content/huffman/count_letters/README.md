A computer stores a text as bits, zeros and ones. Usually each letter gets 8 of them. That is
simple, but wasteful: an e, which you need all the time, takes as much room as a q.

The idea of this project is to give **frequent letters short codes** and rare ones long codes.
Samuel Morse used it for his telegraph, and zip files, PNG pictures and web pages use it today. The
method that you will write was invented by David Huffman in 1952, when he was a student.

### The plan

1. Count how often each letter occurs. This is the task of this section.
2. Build a tree in which frequent letters are close to the root.
3. Read the codes of the letters from the tree.
4. Encode the text.
5. Decode it again.

### Your task

Write `count_letters`. It returns a dictionary (a `HashMap` in Rust) with the number of occurrences
of each letter. Everything in the text counts as a letter here, also spaces.

```text
count_letters("abracadabra")     a: 5, b: 2, r: 2, c: 1, d: 1
```
