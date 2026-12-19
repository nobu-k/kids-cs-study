Your browser runs programs from strangers all day. They could contain mistakes, or bad intentions. So the operating system puts them into a **sandbox**: before each system call, it looks at a list of
rules.

```text
allow  read
deny   write
allow  time
deny   *             everything else
```

The **first** rule that fits decides. And if no rule fits? Then the answer must be no. What has been forgotten should be harmless, not dangerous.

### Your task

Write `may_call`. Each rule is a pair: `True` for allow or `False` for deny, and the name of a call, or `*` for all of them.

### Where you meet it

The question "May this app use your camera?" is such a rule. Firewalls work in the same way, with addresses instead of calls.
