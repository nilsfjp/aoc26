fn main() {
    let path = format!("{}/input", env!("CARGO_PKG_NAME"));
    println!("{}", std::fs::read_to_string(path).unwrap());
}
