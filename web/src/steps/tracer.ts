/**
 * Runs a Python program and records every step of the student's functions: which
 * line comes next, the variables, and all objects that can be reached from them.
 * The result has the type Trace (see trace.ts).
 *
 * This is Python code for Pyodide. All its names start with _cs, because it
 * shares the interpreter with the student's program.
 */
export const TRACER = String.raw`import ast as _cs_ast
import json as _cs_json
import sys as _cs_sys


class _CsStop(BaseException):
    """Ends a program that has run long enough."""


class _CsTracer:
    """Records what the functions in some lines of a program do, line by line."""

    MAX_STEPS = 1000
    # Calls of any function, to end loops outside of the recorded lines.
    MAX_CALLS = 300000
    # Values in all steps together, to limit the size of the result.
    MAX_VALUES = 400000
    # What a single step shows.
    MAX_OBJECTS = 150
    MAX_ITEMS = 40
    MAX_FRAMES = 8

    def __init__(self, source, tree, first, last):
        self.lines = source.split("\n")
        self.first = first
        self.last = last
        self.steps = []
        self.calls = 0
        self.values = 0
        # Objects get small numbers. They are kept, so that no number is used twice.
        self.numbers = {}
        self.kept = []
        self.raising = None
        self.indices = self.find_indices(tree)

    def find_indices(self, tree):
        """Finds expressions like a[i]: the arrays and the positions that a function uses."""
        found = {}
        for function in _cs_ast.walk(tree):
            if not isinstance(function, _cs_ast.FunctionDef):
                continue
            pairs = {}
            for node in _cs_ast.walk(function):
                if isinstance(node, _cs_ast.Subscript) and not isinstance(node.slice, (_cs_ast.Slice, _cs_ast.Constant)):
                    pairs[_cs_ast.unparse(node)] = node
            found[function.name] = list(pairs.values())
        return found

    # Recording

    def is_recorded(self, frame):
        code = frame.f_code
        if code.co_filename != "main.py" or code.co_name == "<genexpr>":
            return False
        return code.co_name == "<module>" or self.first <= code.co_firstlineno <= self.last

    def caller_of(self, frame):
        """The function that has called this one. Generator expressions are parts of functions."""
        frame = frame.f_back
        while frame is not None and frame.f_code.co_name == "<genexpr>":
            frame = frame.f_back
        return frame

    def on_call(self, frame, event, argument):
        self.calls += 1
        if self.calls > self.MAX_CALLS:
            raise _CsStop
        return self.on_event if self.is_recorded(frame) else None

    def on_event(self, frame, event, argument):
        if event == "exception":
            self.raising = (frame, argument[1])
            return self.on_event
        raised = self.raising is not None and self.raising[0] is frame and event == "return" and argument is None
        error = self.raising[1] if raised else None
        self.raising = None
        if self.first <= frame.f_lineno <= self.last:
            if raised:
                self.record(frame, "raise", message=f"{type(error).__name__}: {error}")
            elif event == "return":
                self.record(frame, "return", result=argument)
            else:
                self.record(frame, "line")
        return self.on_event

    def record(self, frame, event, result=None, message=None):
        if len(self.steps) >= self.MAX_STEPS or self.values > self.MAX_VALUES:
            raise _CsStop
        self.heap = {}
        self.queue = []
        variables = self.variables_of(frame)
        step = {
            "event": event,
            "line": frame.f_lineno,
            "stack": self.stack_of(frame),
            "variables": [[name, self.encode(value)] for name, value in variables.items()],
        }
        if event == "return":
            step["result"] = self.encode(result)
        if message is not None:
            step["message"] = message
        while self.queue:
            number, value = self.queue.pop(0)
            self.heap[number] = self.describe(value)
        step["indices"] = self.indices_of(frame, variables)
        step["heap"] = self.heap
        caller = frame
        while caller is not None and self.is_recorded(caller):
            caller = self.caller_of(caller)
        if caller is not None and caller.f_code.co_filename == "main.py":
            step["caller"] = [caller.f_lineno, self.lines[caller.f_lineno - 1].strip()]
        self.steps.append(step)

    def variables_of(self, frame):
        hidden = (type(_cs_sys), type(_cs_json.dumps), type)
        variables = dict(frame.f_locals)
        return {
            name: value
            for name, value in variables.items()
            if not name.startswith(("__", ".")) and not (frame.f_locals is frame.f_globals and isinstance(value, hidden))
        }

    def stack_of(self, frame):
        stack = []
        while frame is not None and self.is_recorded(frame):
            code = frame.f_code
            if code.co_name == "<module>":
                break
            names = code.co_varnames[: code.co_argcount]
            values = [frame.f_locals[name] for name in names if name != "self" and name in frame.f_locals]
            name = "lambda" if code.co_name == "<lambda>" else code.co_name
            stack.append(f"{name}({', '.join(self.short(value) for value in values)})")
            frame = self.caller_of(frame)
        hidden = len(stack) - self.MAX_FRAMES
        if hidden > 0:
            stack[self.MAX_FRAMES - 1 : -1] = [f"... {hidden} more calls ..."]
        return stack[::-1]

    def indices_of(self, frame, variables):
        """The positions in arrays at which the function's expressions look now."""
        result = []
        for node in self.indices.get(frame.f_code.co_name, []):
            try:
                value = self.evaluate(node.value, variables)
                array = value if type(value) in (str, tuple) else self.list_of(value)
                index = self.evaluate(node.slice, variables)
            except (LookupError, AttributeError, TypeError, ValueError, ArithmeticError):
                continue
            if type(array) in (str, tuple) and type(index) is int and len(array) > 1:
                self.add_constant(array, _cs_ast.unparse(node.value))
            if array is not None and type(index) is int and self.numbers.get(id(array)) in self.heap:
                text = _cs_ast.unparse(node.slice).replace("self.", "").replace("_", "", 1 if isinstance(node.slice, _cs_ast.Attribute) else 0)
                entry = [self.numbers[id(array)], index, text]
                if entry not in result:
                    result.append(entry)
        return result

    def add_constant(self, value, name):
        """Adds a string or a tuple to the heap, because the function reads it by position."""
        number = self.numbers.get(id(value))
        if number is None:
            number = self.numbers[id(value)] = len(self.numbers)
            self.kept.append(value)
        items = [item if type(value) is str else self.short(item) for item in value[: self.MAX_ITEMS]]
        self.heap[number] = {"type": "str", "text": name, "kind": "text", "length": len(value), "items": items}

    def evaluate(self, node, variables):
        """Evaluates a simple expression without calling any code of the program."""
        if isinstance(node, _cs_ast.Constant):
            return node.value
        if isinstance(node, _cs_ast.Name):
            return variables[node.id]
        if isinstance(node, _cs_ast.Attribute):
            return vars(self.evaluate(node.value, variables))[node.attr]
        if isinstance(node, _cs_ast.UnaryOp) and isinstance(node.op, _cs_ast.USub):
            return -self.number(node.operand, variables)
        if isinstance(node, _cs_ast.BinOp):
            left, right = self.number(node.left, variables), self.number(node.right, variables)
            operations = {
                _cs_ast.Add: lambda: left + right,
                _cs_ast.Sub: lambda: left - right,
                _cs_ast.FloorDiv: lambda: left // right,
                _cs_ast.Mod: lambda: left % right,
            }
            return operations[type(node.op)]()
        if isinstance(node, _cs_ast.Call) and isinstance(node.func, _cs_ast.Name) and node.func.id == "len":
            value = self.evaluate(node.args[0], variables)
            array = self.list_of(value)
            return len(value if array is None and type(value) in (str, dict, set, tuple) else array)
        if isinstance(node, _cs_ast.Subscript):
            value = self.evaluate(node.value, variables)
            array = self.list_of(value)
            return (value if array is None and type(value) is dict else array)[self.evaluate(node.slice, variables)]
        raise LookupError

    def number(self, node, variables):
        value = self.evaluate(node, variables)
        if not isinstance(value, int):
            raise LookupError
        return value

    # Describing values

    def is_object(self, value):
        """Whether the value is an object of a class of the program."""
        return type(value).__module__ == "__main__" and hasattr(value, "__dict__")

    def list_of(self, value):
        """The list if the value is a list, or an object that contains nothing else."""
        if type(value) is list:
            return value
        if self.is_object(value) and len(vars(value)) == 1:
            (content,) = vars(value).values()
            if type(content) is list and hasattr(type(value), "__setitem__"):
                return content
        return None

    def short(self, value):
        """A value as a short text. It shows as many levels of lists in lists as there is room for."""
        text = self.shorten(value, 1)
        for depth in (2, 3, 4):
            if "..." not in text:
                break
            longer = self.shorten(value, depth)
            if len(longer) > 30:
                break
            text = longer
        return text

    def shorten(self, value, depth):
        kind = type(value)
        if kind is float:
            return f"{value:.6g}"
        if value is None or kind in (bool, int, str):
            text = repr(value)
            return text if len(text) <= 24 else text[:20] + "..." + text[-1]
        brackets = {"list": "[]", "deque": "[]", "tuple": "()", "set": "{}", "dict": "{}"}.get(kind.__name__)
        if brackets is not None:
            if not value:
                return "set()" if kind is set else brackets
            if depth == 0:
                return brackets[0] + "..." + brackets[1]
            shown = list(value.items() if kind is dict else value)[:4]
            if kind is dict:
                texts = [f"{self.shorten(key, depth - 1)}: {self.shorten(item, depth - 1)}" for key, item in shown]
            else:
                texts = [self.shorten(item, depth - 1) for item in shown]
            return brackets[0] + ", ".join(texts) + (", ..." if len(value) > 4 else "") + brackets[1]
        if self.is_object(value):
            fields = [item for item in vars(value).values() if type(item) in (int, float, str)]
            if isinstance(value, (int, float)):
                return repr(value)
            return f"{kind.__name__}({', '.join(self.short(item) for item in fields[:2])})"
        return getattr(value, "__name__", kind.__name__)

    def encode(self, value):
        """A text, or the number of an object in the heap."""
        self.values += 1
        is_list = self.list_of(value) is not None or type(value).__name__ == "deque"
        if not is_list and type(value) not in (dict, set) and (not self.is_object(value) or isinstance(value, int)):
            return self.short(value)
        if self.list_of(value) is not None:
            value = self.list_of(value)
        number = self.numbers.get(id(value))
        if number is None:
            number = self.numbers[id(value)] = len(self.numbers)
            self.kept.append(value)
        if number not in self.heap and len(self.heap) + len(self.queue) < self.MAX_OBJECTS:
            if all(number != waiting for waiting, _ in self.queue):
                self.queue.append((number, value))
        return number

    def describe(self, value):
        kind = type(value)
        result = {"type": kind.__name__, "text": self.short(value)}
        if self.is_object(value):
            fields = list(vars(value).items())[: self.MAX_ITEMS]
            return {**result, "kind": "object", "fields": [[name, self.encode(item)] for name, item in fields]}
        items = list(value.items() if kind is dict else value)
        shown = items[: self.MAX_ITEMS]
        result["length"] = len(items)
        if kind is dict:
            return {**result, "kind": "dict", "entries": [[self.short(key), self.encode(item)] for key, item in shown]}
        return {**result, "kind": "set" if kind is set else "list", "items": [self.encode(item) for item in shown]}


def _cs_study_trace(source, test, first, last):
    """Runs a test, or the whole program if 'test' is None, and returns its steps as JSON."""
    tree = _cs_ast.parse(source, "main.py")
    if test is not None:
        # The last statement runs all tests.
        tree.body.pop()
    tracer = _CsTracer(source, tree, first, last)
    namespace = {"__name__": "__main__"}
    code = compile(tree, "main.py", "exec")
    end, message = "passed", ""
    try:
        if test is None:
            run = lambda: exec(code, namespace)
        else:
            exec(code, namespace)
            run = namespace[test]
        _cs_sys.settrace(tracer.on_call)
        run()
    except _CsStop:
        end = "stopped"
    except SystemExit:
        pass
    except Exception as error:
        end = "failed"
        is_check = type(error).__name__ == "CheckFailed"
        message = str(error) if is_check else f"{type(error).__name__}: {error}"
    finally:
        _cs_sys.settrace(None)
    return _cs_json.dumps({"steps": tracer.steps, "end": end, "message": message})
`;
