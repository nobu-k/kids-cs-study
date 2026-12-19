Your editor marks mistakes before you run a program. Why does it not say "this will run forever"? Suppose somebody sells you
a function `halts(program)` that always knows the answer: `True` if the program stops, and `False` if it runs forever.

You can prove that it is wrong, whatever is inside. Write a program that **asks the function about itself**, and then does the
opposite:

```text
halts says "it stops"           ->   it runs forever
halts says "it runs forever"    ->   it stops
```

So the function is always wrong about this program, and there cannot be such a function. Turing found this proof in 1936.
It is called the **halting problem**.

### Your task

Write the method `run` of the class `Contrary`. Instead of a real endless loop, it returns the text `"runs forever"`, and
otherwise `"stops"`.
