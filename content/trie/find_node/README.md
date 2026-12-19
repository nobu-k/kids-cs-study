Nearly everything you can ask a trie begins in the same way: follow the letters of a text, and see
where you get. So this deserves a method of its own.

```text
       root                find_node("te")     the node e below t
       /  \                find_node("ten")    the node n below that
      i    t               find_node("tx")     None: there is no x below t
      |   / \               find_node("")       the root
      n* e   o*
        / \
       a*  n*
```

### Your task

Write `find_node` (`_find_node` in Python). It returns the node that you reach with the letters of
`text`, or `None` if there is no such node. Whether the node is the end of a word does not matter
here.

### Cost

The method takes one step for each letter. It makes no difference whether the trie contains a
hundred words or a million.
