/// Returns the cells from -size to size after each step, beginning with an empty tape.
fn history(rules: &Rules, size: i32) -> Vec<String> {
    //: begin
    let mut machine = Machine::new('A', "");
    let mut rows = Vec::new();
    while step(&mut machine, rules) {
        let cells = (-size..=size).map(|i| *machine.tape.get(&i).unwrap_or(&'_'));
        rows.push(cells.collect());
    }
    rows
    //: end
}
