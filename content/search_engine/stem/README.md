Who searches for "whales" wants to find "whale" as well. So both the texts and the question are reduced to a **stem**, by cutting off endings:

```text
hunting   hunt ing      hunt
hunted    hunt ed       hunt
hunts     hunt s        hunt
sing      s ing         sing     the rest would be too short
```

It does not matter if the result is a real word. It only matters that related words get the **same** stem.

### Your task

Write `stem`. `ENDINGS` contains the endings, the longest one first. Cut off the first one that fits, if at least three letters remain.

### How good is it?

"wolves" becomes "wolv", and "wolf" stays. Real stemmers for English have about 60 rules, and those for Finnish have many more.
