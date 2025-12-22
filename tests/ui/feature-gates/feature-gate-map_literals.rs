use std::collections::HashMap;

fn main() {
    let _map: HashMap<&str, i32> = { "a", 1 };
    //~^ ERROR is experimental
}

