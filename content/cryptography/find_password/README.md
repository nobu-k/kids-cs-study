A good website does not store your password, but only its **fingerprint** (a *hash*): a number that is easy to calculate from the
password, but not the other way around. If a thief steals the list, they do not have the passwords.

But people like simple passwords. So the thief takes a list of the most popular ones, calculates all their fingerprints, and
compares:

```text
stolen       fingerprint 2b3d…

"123456"     fingerprint 62aa…     no
"password"   fingerprint fa3c…     no
"dragon"     fingerprint 2b3d…     found!
```

### Your task

Try it yourself, to understand why a good password is not in any list. Write `find_password`: it returns the word with the stolen
fingerprint, or `None`.

`fingerprint` is provided. It is only a toy. Real programs use functions that are slow on purpose, like Argon2.
