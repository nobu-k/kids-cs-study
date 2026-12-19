/// Returns all ways to choose some of the positive `numbers` with the sum `total`.
fn choose_numbers(numbers: &[u64], total: u64) -> Vec<Vec<u64>> {
    let mut ways = Vec::new();
    search(numbers, total, &mut Vec::new(), &mut ways);
    ways
}

/// Adds to `ways` all ways to reach the rest `total`, after `chosen` was chosen.
fn search(numbers: &[u64], total: u64, chosen: &mut Vec<u64>, ways: &mut Vec<Vec<u64>>) {
    //: bug
    if total == 0 {
        ways.push(chosen.clone());
        return;
    }
    for (i, &number) in numbers.iter().enumerate() {
        if number <= total {
            chosen.push(number);
            search(&numbers[i + 1..], total - number, chosen, ways);
        }
    }
    //: begin
    if total == 0 {
        ways.push(chosen.clone());
        return;
    }
    for (i, &number) in numbers.iter().enumerate() {
        if number <= total {
            chosen.push(number);
            search(&numbers[i + 1..], total - number, chosen, ways);
            chosen.pop();
        }
    }
    //: end
}
