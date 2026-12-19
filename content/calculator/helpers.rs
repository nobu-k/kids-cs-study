/// Returns an expression as text, with brackets around every operation.
fn describe(expression: &Expression) -> String {
    match expression {
        Expression::Number(value) => value.to_string(),
        Expression::Name(name) => name.clone(),
        Expression::Operation(left, operator, right) => {
            format!("({} {operator} {})", describe(left), describe(right))
        }
    }
}

type Parser = fn(&mut VecDeque<String>) -> Result<Expression, String>;

/// Compares the tree for the words of `text`, and the words that are left.
#[track_caller]
fn check_parse(parse: Parser, text: &str, expected: &str, rest: &str) {
    let mut words: VecDeque<String> = text.split_whitespace().map(str::to_owned).collect();
    let result = parse(&mut words).map(|expression| describe(&expression));
    check_equal(
        &format!("the tree for {text}"),
        result,
        Ok(expected.to_owned()),
    );
    let left: Vec<String> = words.into();
    check_equal(
        &format!("the words that are left after {text}"),
        left.join(" ").as_str(),
        rest,
    );
}

fn number(value: f64) -> Box<Expression> {
    Box::new(Expression::Number(value))
}

fn name(name: &str) -> Box<Expression> {
    Box::new(Expression::Name(name.to_owned()))
}

fn operation(left: Box<Expression>, operator: char, right: Box<Expression>) -> Box<Expression> {
    Box::new(Expression::Operation(left, operator, right))
}
