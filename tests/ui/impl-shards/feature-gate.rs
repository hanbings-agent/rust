trait A {
    fn a(&self) {}
}

struct B;

impl A for B fn a(&self) {}
//~^ ERROR `impl` shards are experimental

fn main() {}

