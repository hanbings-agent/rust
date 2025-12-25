// Testing that explicit `ignored` placeholders need the feature gate

fn main() {
    let (a, ignored) = (1, 2);
    //~^ ERROR explicit `ignored` binding placeholders are experimental
    let _ = a;
}

