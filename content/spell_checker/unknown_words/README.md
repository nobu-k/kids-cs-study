Your phone underlines a word in red and suggests another one. In this project you write such a
program. It has two halves:

1. **Find the mistakes.** A word is suspicious if it is not in the dictionary.
2. **Suggest something better.** Find the words in the dictionary that look most similar.

The second half is the interesting one. A dictionary has some 100,000 words, and the answer has to
be there at once. The plan is to combine two things that you know from other chapters: the **edit
distance** says how similar two words are, and a **trie** makes it unnecessary to look at every
word.

### Your task

Begin with the first half. Write `unknown_words`. It returns the words of the text that are not in
`dictionary`, in the order of the text. If a wrong word occurs several times, report it only once.

```text
"The dog and teh cat and teh mouse"     with the, dog, and, cat, mouse: only teh
```

`words_of(text)` is provided. It splits a text into its words, and turns capital letters into small
ones.

### Cost

`dictionary` is a set, so each question is O(1) on average. It does not matter how many words it
has.
