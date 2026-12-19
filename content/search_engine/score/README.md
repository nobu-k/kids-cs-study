A million texts contain the words. Which one comes first? Two ideas are enough for a good order:

- A text in which the word appears **often** fits better.
- A word that is in **few** texts is more important. For "the whale", the word "the" says nothing, because it is everywhere.

```text
1024 texts      found in     weight = log2(1024 / found in)
the             1024          0
ship             256          2
whale              8          7
```

The score of a text is the sum over the words of the question: how often the word appears in the text, times its weight.

### Your task

Write `score`. For each word of the question, you get a pair: how many times it appears in this text, and in how many texts it was found.

### Its name

This formula is called **tf-idf** and comes from 1972. The variant BM25 is still the first step in most search engines.
