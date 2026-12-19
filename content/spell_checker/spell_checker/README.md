There is nothing to write in this section. Press **Run**. The program finds the mistakes in a short
letter and suggests better words.

To check your own text, open **Standard input** below the code and write it there. The dictionary is
small: it has only a few hundred common words, so many right words are unknown. A real one has
100,000 words or more, but thanks to the trie your program could handle it.

### Ideas for going on

- **Swapped letters** like in `recieve` are among the most frequent mistakes. Here they count as two
  changes. Can you change `next_row` so that swapping two letters is a single change? You need the
  row before the previous one, too.
- **Keys that are next to each other**, like n and m, are easily confused. Replacing them could cost
  less than replacing a by p.
- **The words before** tell you a lot: after "a cup of", `tea` is more likely than `ten`. This is
  how the keyboards of phones find the right word.
