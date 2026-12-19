/// Returns the tree of an expression: the text is "print" and the expression.
fn parse_one(text: Text) -> Expression {
    match parse(text).pop() {
        Some(Statement::Print(expression)) => expression,
        _ => panic!("print and an expression are expected"),
    }
}

/// Runs the code on the machine. Returns the output and the number of steps.
fn execute_code(code: &[Instruction], variables: &[(Text, i64)]) -> (Vec<i64>, usize) {
    let mut variables: HashMap<Text, i64> = variables.iter().copied().collect();
    let (mut stack, mut output) = (Vec::new(), Vec::new());
    let (mut position, mut steps) = (0, 0);
    while position < code.len() {
        steps += 1;
        assert!(steps <= 10000, "the code has not stopped after 10000 steps");
        let instruction = &code[position];
        position += 1;
        match instruction {
            Instruction::Push(value) => stack.push(*value),
            Instruction::Calculate(operator) => {
                let right = stack.pop().expect("a value on the stack");
                let left = stack.pop().expect("a second value on the stack");
                stack.push(apply(operator, left, right));
            }
            Instruction::Load(name) => stack.push(variables[name]),
            Instruction::Store(name) => {
                let value = stack.pop().expect("a value on the stack");
                variables.insert(name, value);
            }
            Instruction::Print => output.push(stack.pop().expect("a value on the stack")),
            Instruction::Skip(count) => position = position.wrapping_add_signed(*count),
            Instruction::SkipIfZero(count) => {
                if stack.pop().expect("a value on the stack") == 0 {
                    position = position.wrapping_add_signed(*count);
                }
            }
        }
    }
    (output, steps)
}

/// Compiles and runs a program, and checks what it prints.
#[track_caller]
fn check_output(
    compile: fn(&Block) -> Code,
    text: Text,
    variables: &[(Text, i64)],
    expected: &[i64],
) {
    let code = compile(&parse(text));
    let (output, _) = execute_code(&code, variables);
    let what = format!("the output of {text:?} with {variables:?}, compiled to {code:?}");
    check_equal(&what, output, expected.to_vec());
}
