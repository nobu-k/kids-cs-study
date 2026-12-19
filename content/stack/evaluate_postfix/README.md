Usually an operator stands between its operands: `3 + 4`. In **postfix notation** it stands after
them: `3 4 +`. That looks odd, but it needs neither brackets nor rules about what comes first:

```text
(3 + 4) * 2    becomes   3 4 + 2 *
3 + 4 * 2      becomes   3 4 2 * +
```

It is also easy to evaluate with a stack. Go through the expression from left to right:

```text
        3      4      +      2      *
              | 4 |         | 2 |
       | 3 |  | 3 |  | 7 |  | 7 |  | 14 |
```

A number goes on the stack. An operator takes the top two numbers off the stack and puts the
result back. At the end, the stack holds one number: the value of the expression.

### Your task

Write `evaluate_postfix`. The expression is given as a list of words, which are numbers and the
operators `+`, `-` and `*`. The function `calculate` is provided. It returns e.g. 7 for 3, `+` and 4.

For `-`, the order matters: `9 4 -` means 9 - 4. Which of the two numbers do you get first when
you take them off the stack?

To turn a word into a number, use `int(word)` in Python and `word.parse().unwrap()` in Rust.

### Where it is used

Many virtual machines work like this, e.g. those of Python, Java and WebAssembly: their
instructions take operands off a stack and push the result.
