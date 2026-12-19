From now on, the programs have a gap, and you fill it. This first exercise is easy, so that you can get
to know the page.

### Your task

Write `total`. It returns the sum of all numbers in a list:

```text
total of  4 8 1   =  13
```

### How it works

1. Your part of the program is marked with a blue line. Everything else is given, and you can unfold
   it by clicking on it.
2. Press **Run**. The tests call your function and compare the result with the right one. At first
   they fail. Click on a failed test to see what was expected and what your function has returned.
3. Write the code and run it again, until all tests have passed.
4. If something goes wrong, press **Step through** (Python only). It shows line by line what your
   program does, and the values of its variables.
5. If you are stuck, there are hints below the code. The first one is only a nudge, and the last one
   says nearly everything. After them, you can look at an answer.

Your code is stored in this browser, so you can continue whenever you want. Some days after you have
solved a section, the start page asks you a question about it. This helps you to remember.

### Types in Python

The first line of a Python function says which types its values have:

```python
def total(numbers: list[int]) -> int:
```

`numbers` is a list of whole numbers, and the function returns a whole number. You will also see:

- `float`, `str` and `bool`: a number like 2.5, a text, and `True` or `False`
- `dict[str, int]`: a dictionary that finds a whole number for a text
- `tuple[int, str]`: a pair of a whole number and a text
- `int | None`: a whole number, or `None` if there is none
- `Callable[[int], bool]`: a function that gets a whole number, and returns `True` or `False`
- `Any`: every value is fine
- `type Maze = list[list[str]]`: a short name for a long type

Python does not check them while your program runs. They are there for you, the reader, and you do not
have to write any yourself.

### Keys in the editor

| Key | What it does |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>Enter</kbd> | Runs the program |
| <kbd>Tab</kbd> and <kbd>Shift</kbd>+<kbd>Tab</kbd> | Indents the selected lines, or the other way round |
| <kbd>Ctrl</kbd>+<kbd>/</kbd> | Turns the selected lines into comments, and back |
| <kbd>Esc</kbd>, then <kbd>Tab</kbd> | Leaves the editor |
