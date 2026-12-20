#![feature(test)]

use std::env;

mod day01;
mod day01_ai;
mod day02;

pub fn main() {
    if let Some(day) = env::args().nth(1) {
        match day.as_str() {
            "01" | "01-handwritten" => day01::main(),
            "01-ai" => day01_ai::main(),
            _ => {
                panic!("invalid argument for \"day\": {}", day)
            }
        }
    } else {
        day01::main();
        day02::main();
    }
}
