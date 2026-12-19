How similar are two words? One answer is the **edit distance**: the smallest number of changes that
turn one word into the other one. A change is to insert a letter, to delete a letter, or to replace
a letter by another one.

```text
plan  --->  lan  --->  lane          distance 2: delete p, insert e
```

Spell checkers use it to find the word that you probably meant, and biologists compare genes in this
way.

### The idea

Look at the **last letters** of the two words.

- If they are **equal**, they need no change. The distance is the same as without them.
- If they are **different**, there are three possibilities. Take the best one, plus 1 for the change:

```text
from "plan" to "lane"

replace n by e     then "pla"  must become "lan"       without both letters      diagonal
delete n           then "pla"  must become "lane"      without the first letter  above
insert e           then "plan" must become "lan"       without the second one    left
```

### Your task

Write `fewest_changes`. It gets the two last letters, and the three distances that are known already. The
names say where they will be in the table of the next section:

- `diagonal`: the distance without both letters
- `above`: the distance without the letter of the first word
- `left`: the distance without the letter of the second word
