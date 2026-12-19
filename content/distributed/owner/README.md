A million photos are distributed among several computers. Nobody wants to keep a list of who has what, so there has to be a **rule**. The trick is a
ring, like a clock with 100 places:

```text
computers at     10      35      70
photo with place 20  ->  35       the next computer clockwise
photo with place 70  ->  70
photo with place 90  ->  10       once around
```

Each photo belongs to the next computer, clockwise. The place of a photo is calculated from its name, with a hash function.

If a computer is added or fails, only its neighbor is affected. All other photos stay where they are.

### Your task

Write `owner`. `computers` contains the sorted places of the computers.
