A circuit has no `if`. All its gates always work. Nevertheless, it can decide: it calculates both possibilities, and
lets only one of them **pass**.

```text
select = 0    the output is a
select = 1    the output is b
```

An AND gate is like a door: if one input is 0, the output is 0, whatever the other one says. If it is 1, the other one
passes through.

### Your task

Write `choose` with the gates from the earlier sections. This circuit is called a *multiplexer*. The processor uses it
everywhere, for example to pick the result of the addition or of the subtraction.
