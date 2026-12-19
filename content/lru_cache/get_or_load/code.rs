impl Cache {
    /// Returns the value for `key`. If it is unknown, gets it from `load(key)` and stores it.
    pub fn get_or_load(&mut self, key: &str, load: impl FnOnce(&str) -> i64) -> i64 {
        //: begin
        if let Some(value) = self.get(key) {
            return value;
        }
        let value = load(key);
        self.put(key, value);
        value
        //: end
    }
}
