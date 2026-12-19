A **container** is a process that sees its own files, as if it had a computer for itself. If each of 100 containers had a copy of a whole system, the disk would be full. So the files
consist of **layers**, which are shared:

```text
top       app.conf: "debug"                 only for this container
          app.py    old.log: deleted        the program
bottom    app.conf: "normal"   old.log      the system, shared by all

what the container sees:   app.conf "debug", app.py
```

You look from above. The first layer that contains a file hides all others below. To delete a file, a layer says "this file is gone".

### Your task

Write `read_file`. `layers` are maps from a path to its content, the top one first. `None` as content means deleted. Return the content, or `None`.

### You know this already

It is the same as `get` in the topic Your own key-value store. Good ideas appear again and again.
