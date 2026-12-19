You pack for a trip, and you think about a tent, a map and a book. Which choices do you have? Nothing
at all, only the tent, the tent and the book, and so on. In mathematics, each choice is called a
**subset**.

Look at the first thing only. There are two possibilities: you take the tent, or you leave it at home.
In **both** cases, you still have to choose from the map and the book, and that is the same problem with
one thing less:

```text
                         subsets([1, 2, 3])
                   without 1           with 1
                       ↓                  ↓
subsets([2, 3]):   [] [3] [2] [2, 3]   [1] [1, 3] [1, 2] [1, 2, 3]
```

### Your task

Write `subsets`. It returns a list of all choices, each of them a list. The order of the choices does not
matter, but in each choice, the elements have the same order as in `items`.

What is the result for an empty list? Be careful, this is where most mistakes happen.

### Cost

Each element **doubles** the number of choices: **O(2ⁿ)**, which is called *exponential*. Trying all
choices is easy to write, and it is fine for few elements. But it soon becomes hopeless:

| n | Choices |
|---|---|
| 10 | 1,024 |
| 20 | 1,048,576 |
| 50 | 1,125,899,906,842,624 |

For many such problems, dynamic programming is a way out.
