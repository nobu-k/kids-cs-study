`is_balanced` checks whether all brackets in a text have a partner. It uses a stack, just as in the
chapter Stack. The programmer tried it with `(a + b)`, with `(]` and with `)(`, and was satisfied.

### The method: make a list of all cases

Programs often fail for a **kind** of input that nobody thought of. So make a complete list. What
can go wrong with brackets?

1. A closing bracket has a partner, but of the wrong kind: `(]`
2. A closing bracket has no partner at all: `)`
3. ... is there anything else?

For each case, point at the line of the program that takes care of it. If you cannot find one, you
have found the mistake.

### Your task

Find the mistake and correct it.
