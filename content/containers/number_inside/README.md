Inside of a container, the first process has the number 1, as if the computer had just been started. Outside, the same process has another number. The operating system keeps a **second numbering** for each
container:

```text
outside     container    inside
  1         -
840         shop         1
841         blog         1
902         shop         2
955         shop         3
```

A process sees only the processes of its own container. It cannot even ask for the others, because in its world, they have no number.

### Your task

Write `number_inside`. `processes` contains pairs of the number outside and the container, sorted by the number. Return the number inside of the process `wanted`. The numbers inside are given in the order
of the numbers outside.

### Namespaces

Linux can do the same with users, network cards and the names of computers. A container is nothing else than a process with all of these.
