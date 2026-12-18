#[derive(Clone, Copy, PartialEq)]
enum State {
    New,
    Active,
    Done,
}

impl Graph {
    /// Returns whether there is a way that leads back to where it began.
    pub fn has_cycle(&self) -> bool {
        let mut states = vec![State::New; self.len()];
        for node in 0..self.len() {
            if states[node] == State::New && self.finds_cycle(node, &mut states) {
                return true;
            }
        }
        false
    }

    /// Visits `node`, which is new. Returns whether there is a cycle behind it.
    fn finds_cycle(&self, node: usize, states: &mut [State]) -> bool {
        //: begin
        states[node] = State::Active;
        for &neighbor in &self.neighbors[node] {
            if states[neighbor] == State::Active {
                return true;
            }
            if states[neighbor] == State::New && self.finds_cycle(neighbor, states) {
                return true;
            }
        }
        states[node] = State::Done;
        false
        //: end
    }
}
