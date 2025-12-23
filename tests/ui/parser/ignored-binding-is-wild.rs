fn main() {
    let (a, ignored) = (1, 2);
    let _ = a;
    let _ = ignored; //~ ERROR cannot find value `ignored` in this scope
}

