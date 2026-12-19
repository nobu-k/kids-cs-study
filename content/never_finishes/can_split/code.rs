use std::collections::HashSet;

/// Returns whether the values can be split into two groups with the same sum.
fn can_split(values: &[u64]) -> bool {
    let total: u64 = values.iter().sum();
    if total % 2 == 1 {
        return false;
    }
    let half = total / 2;
    //: bug
    can_reach(values, half)
}

/// Returns whether some of the values have this sum.
fn can_reach(values: &[u64], amount: u64) -> bool {
    if amount == 0 {
        return true;
    }
    let Some((&value, others)) = values.split_first() else {
        return false;
    };
    can_reach(others, amount) || (value <= amount && can_reach(others, amount - value))
    //: begin
    let mut reachable = HashSet::from([0]);
    for value in values {
        let more: Vec<u64> = reachable.iter().map(|amount| amount + value).collect();
        reachable.extend(more);
    }
    reachable.contains(&half)
    //: end
}
