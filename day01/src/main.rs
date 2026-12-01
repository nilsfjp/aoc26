fn main() {
    let path: std::path::PathBuf = std::path::Path::new(env!("CARGO_PKG_NAME")).join("input");
    println!("Reading input from this path: {}", path.display());

    let text: String = std::fs::read_to_string(path).unwrap();
    println!("The input text has {} lines", text.lines().count());

    let mut counts: [u64; 1000] = [0; 1000];
    for line in text.lines() {
        let number: usize = line.parse::<usize>().unwrap();
        counts[number] += 1;
    }

    let mut pairs: Vec<(usize, &u64)> = Vec::new();
    for (number, count) in counts.iter().enumerate() {
        if *count > 0 {
            pairs.push((number, count));
        }
    }
    pairs.sort_by_key(|pair: &(usize, &u64)| std::cmp::Reverse(pair.1));

    let mut product: usize = 1;
    for &(number, count) in pairs.iter().take(3) {
        println!("{} appeared {} times", number, count);
        product *= number;
    }
    // day01 part 1: 71020800
    println!(
        "The product of the three most common numbers is: {}",
        product
    );

    product = 1;
    pairs.sort_by_key(|pair: &(usize, &u64)| pair.1);
    for &(number, count) in pairs.iter().take(3) {
        println!("{} appeared {} times", number, count);
        product *= number;
    }
    // day01 part 2: 31507434
    println!(
        "The product of the three least common numbers is: {}",
        product
    );
}
