The second half of moving an entry: put it at the beginning of the list, because it is the most
recently used one now. The beginning is between `ends` and the entry that is first so far.

```text
before   ends <---> C <---> A              after   ends <---> B <---> C <---> A
```

### Your task

Write `link_first`. Four links have to be set:

1. The new entry's previous one is `ends`.
2. Its next one is the entry that was first.
3. The entry that was first gets the new entry as its previous one.
4. The next one of `ends` is the new entry.

The order is important. If you begin with the last one, you no longer know which entry was first.

Does it work with an empty list, too? Then `ends` is its own next entry. Follow the four steps with
your finger.
