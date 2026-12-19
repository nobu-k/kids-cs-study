Many values are needed only for some time: "this user is logged in" for an hour, "the weather in Oslo" for ten minutes. So stores like Redis let you
say when a value **expires**:

```text
            value    expires at
session:7   Ana      1000
weather     rain      400

now = 500   session:7 is still there, weather is gone
```

Checking all keys every second would be slow. So the store is lazy: it looks at the time only when **somebody asks** for the key.

### Your task

Write `get_fresh`. It returns the value, or `None` if the key does not exist or has expired. At the time `expires` itself, the value is gone already.

### What about keys that nobody asks for?

They would fill the memory. So Redis also checks a few random keys now and then.
