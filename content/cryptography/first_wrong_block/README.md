How can you store a list so that nobody can change an old entry secretly? Each **block** stores a fingerprint of its text **and of
the fingerprint before it**:

```text
block 0                  block 1                  block 2
"Ana pays Ben 5"         "Ben pays Cem 2"         "Cem pays Ana 1"
link(0, text)   ------>  link(block 0, text) -->  link(block 1, text)
```

If somebody changes the text in block 0, its fingerprint is wrong. If they repair it, the one of block 1 is wrong, and so on. Git
stores your commits in the same way.

### Your task

Write `first_wrong_block`. Each block is a pair: the text and the stored fingerprint. Return the position of the first block
whose fingerprint is wrong, or `None` if the chain is in order.
