/// Returns who is inside, and who is waiting, after all events.
fn who_waits<'a>(events: &[(&str, &'a str)], places: usize) -> (Vec<&'a str>, Vec<&'a str>) {
    let mut inside = Vec::new();
    let mut waiting = VecDeque::new();
    for &(action, name) in events {
        //: bug
        // TODO: write your code here
        waiting.push_back(name);
        inside.push(name);
        //: begin
        if action == "leave" {
            inside.retain(|&other| other != name);
        } else {
            waiting.push_back(name);
        }
        if inside.len() < places {
            inside.extend(waiting.pop_front());
        }
        //: end
    }
    (inside, waiting.into())
}
