#![feature(test)]

use std::env;

mod day01;
mod day01_ai;
mod day02;
mod day02_ai;
mod day03;
mod day03_ai;
mod day04;
mod day04_ai;

pub fn main() {
    if let Some(day) = env::args().nth(1) {
        match day.as_str() {
            "01" | "01-handwritten" => day01::main(),
            "01-ai" => day01_ai::main(),
            "02" | "02-handwritten" => day02::main(),
            "02-ai" => day02_ai::main(),
            "03" | "03-handwritten" => day03::main(),
            "03-ai" => day03_ai::main(),
            "04" | "04-handwritten" => day04::main(),
            "04-ai" => day04_ai::main(),
            _ => {
                panic!("invalid argument for \"day\": {}", day)
            }
        }
    } else {
        day01::main();
        day02::main();
        day03::main();
        day04::main();
    }
}
