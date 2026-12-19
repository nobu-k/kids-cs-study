`fewest_for` finds the answer for an amount if it knows the answers for **all smaller ones**. Where do
they come from?

Ask for them, with recursion. For the amount 6 and the coins 1, 3 and 4, you need the answers for 5, 3 and
2. These ask for even smaller amounts, and many of them ask for the same ones:

```text
6 asks for 5, 3, 2
5 asks for 4, 2, 1
4 asks for 3, 1, 0
3 asks for 2, 0
```

So you need a **memo**. It is a hash map from the amount to the fewest coins. It begins with a single
entry, which needs no calculation: the amount 0 needs 0 coins.

### Your task

Write `fewest_with_memo`, this time from the first line to the last. Take the idea of `fewest_for`: try
every coin as the last one. The difference is where the answer for the rest comes from.

`None` means that it is impossible to pay an amount. That is an answer, too. Write it down like the
others.

### Cost

O(a · c) for the amount a and c coins: there are a questions, and for each of them, every coin is tried once.
Without the memo, it would be exponential.
