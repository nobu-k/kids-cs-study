use std::io::Read;

const PROGRAM: &str = "price = 20
count = 3
total = price * count
total - total * 0.1
(price + 5) * count
price +
";

fn main() {
    let mut program = String::new();
    std::io::stdin().read_to_string(&mut program).unwrap();
    if program.is_empty() {
        program = PROGRAM.to_owned();
    }
    let mut variables = HashMap::new();
    for line in program.lines().filter(|line| !line.trim().is_empty()) {
        let result = match run_line(line, &mut variables) {
            Ok(value) => value.to_string(),
            Err(message) => format!("mistake: {message}"),
        };
        println!("{line:<24} {result}");
    }
}
