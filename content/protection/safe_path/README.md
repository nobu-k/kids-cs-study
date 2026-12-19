A web server shows the files in one folder: `/photos/cat.png` leads to `cat.png` in `photos`. But `..` means "one folder up". What if somebody asks for this?

```text
photos/../../../etc/passwords

photos        photos
..            (empty)
..            leaves the folder of the server!
```

Mistakes like this one have opened thousands of servers. Looking for `..` in the text is not enough, because `photos/../photos/cat.png` is fine. The path has to be followed.

### Your task

Write `safe_path`. It returns the parts of the path without `..`, `.` and empty parts, or `None` if the path leaves the folder **at any moment**.
