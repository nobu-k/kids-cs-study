#: baseline The memory: which object refers to which others
# The memory is a dict. The keys are the numbers of the objects, and the values are
# lists of the objects that they refer to:
#
#     {1: [2, 3], 2: [], 3: [2], 4: [3]}
#
# The roots are the objects that the variables of the program refer to.
type Memory = dict[int, list[int]]


#: sections
