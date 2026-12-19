In this chapter, exponential growth was the enemy. But sometimes, you **want** a program never to finish: the one
that tries to guess your password.

Suppose that somebody has stolen the protected passwords of a web site, and tries all possible ones: *aaaaaaaa*,
*aaaaaaab*, and so on. With special hardware, 100 billion guesses per second are realistic if the site has protected
them badly.

```text
only small letters, 26 symbols

length 1              26 passwords
length 2        26 · 26 = 676
length 3   26 · 26 · 26 = 17,576          each letter multiplies the work by 26
```

### Your task

Write `safe_length`. It returns the shortest length for which trying all passwords of this length takes at least
the given number of years. A year has 365 days here.

### What comes out

With 100 billion guesses per second, trying all passwords takes:

| length | 26 small letters | 95 symbols of the keyboard |
|---|---|---|
| 8 | 2 seconds | 18 hours |
| 12 | 11 days | 171,000 years |
| 16 | 13,800 years | 14 trillion years |
| 20 | 6 billion years | hopeless |

So **length** is worth more than strange symbols: 16 small letters are far better than 8 symbols of all kinds. That
is true if they are chosen at random. Words, names and dates are tried first. This is why a password manager, or
several random words in a row, are a good idea.

### Cost

Here, the cost for the defender is O(n), one more letter to type. For the attacker, it is O(26ⁿ). Encryption is
built on such a difference, too.
