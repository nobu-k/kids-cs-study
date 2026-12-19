/// Returns whether the first rule that fits allows the call.
fn may_call(rules: &[(bool, &str)], call: &str) -> bool {
    //: begin
    let first = rules.iter().find(|(_, name)| *name == call || *name == "*");
    first.is_some_and(|(allowed, _)| *allowed)
    //: end
}
