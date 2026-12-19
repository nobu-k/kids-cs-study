Never store passwords. Somebody will steal the file one day. So the system stores only a **hash**: a number that is easy to calculate from the password, but not the other way around.

That is not enough. Many people use the same password, and thieves have lists with the hashes of millions of them. So each user gets another random text, the **salt**:

```text
user   salt    stored
ana    x7f     digest("x7f" + "sesame")       different numbers,
ben    q2k     digest("q2k" + "sesame")       although the password is the same
```

The salt is not secret. But now, a ready-made list is useless.

### Your task

Write `check_password`. `stored` is a pair of the salt and the hash. Does the password belong to it?

### Slow on purpose

Real systems use functions like Argon2, which take a tenth of a second. You do not notice it, but somebody who wants to try a billion passwords does.
