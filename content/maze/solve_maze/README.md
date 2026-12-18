All parts are ready. This is what they do, and what they hand over to the next one:

```text
text  --parse_maze-->  maze  --find_cell-->  start and goal
                         |
                         +--explore-->  previous cells
                                             |
                                             +--walk_back-->  path
                                                                |
text  <--draw_path----------------------------------------------+
```

### Your task

Write `solve_maze`. It gets the map as text and returns the map with the shortest way drawn into it.
If there is no way from `S` to `G`, it returns `None`. There is always an `S` and a `G` on the map.

Everything that you need is provided: open the folded code to see the functions of the earlier
sections. When the tests pass, your program has solved a maze that takes a person a while. The
output shows the way.

### Other mazes

Look back at what each part knows. Only `parse_maze`, `find_cell` and `draw_path` know that there is
a text with the characters `S` and `G`. Only `open_neighbors` knows the rules for moving. So if it
were allowed to walk diagonally, or if there were doors that lead to another place, you would change
`open_neighbors` and nothing else.

And if some cells took longer to cross than others, like mud or water? Then the edges would have
weights, and Dijkstra's algorithm would take the place of breadth-first search.
