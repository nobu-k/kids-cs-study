"New York" is something else than a text with a new car and the city of York. Who writes a question in quotation marks wants the words **next to each
other**. So the index must also store at which places of a text a word stands:

```text
0    1     2    3  4    5     6
the  new   york of new  jersey ...

new    1   4
york   2            2 = 1 + 1, so "new york" begins at 1
```

### Your task

Write `follows`. It gets the places of two words in the same text, and returns the places at which the first word is directly followed by the second one.

### What it costs

An index with places is several times larger than one without. But it also helps to rank the results: words that stand close to each other often
belong together.
