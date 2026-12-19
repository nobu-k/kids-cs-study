//: include ../shared/settings.rs

//: baseline story(): the text that the model learns from
use std::collections::BTreeMap;

/// Returns the words of the text that the model learns from.
fn story() -> Vec<&'static str> {
    "
    the old fox lives in the forest . the fox likes the river . in the morning the fox
    goes to the river . the bear lives near the river . the bear likes the old forest .
    in the evening the bear goes to the forest and the fox sleeps . the owl sleeps in the
    morning . in the night the owl likes the quiet forest . the fox likes the bear and the
    bear likes the fox . near the river the owl sings . in the night the fox sings near
    the river . the old bear sleeps .
    "
    .split_whitespace()
    .collect()
}

//: sections
