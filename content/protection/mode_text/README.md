On Unix, each file belongs to a **user** and to a **group**. Nine bits say what is allowed: three for the owner, three for the group, and three for all others. They mean read, write and
execute:

```text
        owner   group   others
bits    1 1 1   1 0 1   0 0 0
        r w x   r - x   - - -         rwxr-x---
```

`ls -l` shows this text for each file. As each group of three bits is a digit from 0 to 7, people also write 750.

### Your task

Write `mode_text`. It returns the nine letters for a number with nine bits.

### Windows and others

Other systems have longer lists: this user may read, that group may write. They are more precise, but harder to understand.
