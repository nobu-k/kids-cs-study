All parts are ready. A program in your language consists of many lines, and some of them may contain a mistake. This should not stop the whole program:

```text
price = 20          20
price * 3           60
price +             mistake: the input ends too early
price / 2           10
```

### Your task

Write `run_program`. It returns a text for each line: the value, or `mistake: ` and the message. In Python, format the value with `f"{value:g}"`, so that 20.0 becomes
20.

Then write a program in **your own language**: open **Standard input** below the code, enter it there, and press Run again.

### What could come next?

- **Negative numbers** like `-5`. Which function has to know about them?
- **Powers** like `2 ^ 10`. They come before products.
- **Conditions and loops.** The chapter **Your own language** shows how.
