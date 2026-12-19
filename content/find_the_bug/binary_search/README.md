`binary_search` looks for a number in a sorted list. It looks at the middle, and continues with one
half. It finds most numbers, but not all of them.

### The method: make it small

It is hard to follow a program with a list of 100 numbers. So look for the **smallest** input that
still fails. If the list `[2, 4, 6, 8]` fails, does `[2, 4]` fail, too? And `[2]`? What about the
empty list?

With a tiny input, you can do in your head what the program does. Many mistakes are already visible
in a list with one or two elements, because they are at the **edges**: the first element, the last
one, or the moment when only one is left.

### Your task

Find the smallest input that fails. Go through the function in your head, for a list with one number
and then for one with two numbers. In Python, you can also add your own calls below the function,
like `print(binary_search([2], 2))`. Then find the mistake and correct it.
