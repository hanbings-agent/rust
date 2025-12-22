//@ edition: 2021

#![allow(irrefutable_let_patterns)]

fn _if() {
    if let 0 = 1, let 1 = 2 {}
    //~^ ERROR let chains are only allowed in Rust 2024 or later
    //~| ERROR let chains are only allowed in Rust 2024 or later

    if true, let 0 = 1 {}
    //~^ ERROR let chains are only allowed in Rust 2024 or later
}

fn _while() {
    while let 0 = 1, let 1 = 2 {}
    //~^ ERROR let chains are only allowed in Rust 2024 or later
    //~| ERROR let chains are only allowed in Rust 2024 or later

    while true, let 0 = 1 {}
    //~^ ERROR let chains are only allowed in Rust 2024 or later
}

fn main() {}

