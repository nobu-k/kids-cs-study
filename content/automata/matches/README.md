Now the rule that makes patterns powerful:

```text
x*       matches any number of x, also none

go*al    matches gal, goal, gooooal
.*       matches everything
```

The difficulty: how many characters should the star take? With `a.*b` and the text `abcb`, it has to take `bc`, and not stop
at the first `b`. You cannot know this in advance. So **try both**: the star is finished, or it takes one more character.

### Your task

Write `matches`, for patterns with letters, dots and stars. It is the function from the last section with one more case.
The variable `fits` already says whether the first character of the text fits.
