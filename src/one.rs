use std::collections::HashMap;
use std::fs;

pub fn run() {
    let filename = String::from("data/one/input.txt");
    let content = fs::read_to_string(filename)
        .expect("We could not read the file - is the path correct?");
    let lines: Vec<u32> = content.lines().filter_map(|l| l.trim().parse().ok()).collect();
    
    let mut counts: HashMap<u32, u32> = HashMap::new();
    for l in lines {
        let count = counts.entry(l).or_insert(0);
        *count += 1;
    }

    let mut count_vec: Vec<(&u32, &u32)> = counts.iter().collect();
    count_vec.sort_by(|a, b| b.1.cmp(a.1));

    let top_three_prod = count_vec[0].0 * count_vec[1].0 * count_vec[2].0;
    println!("Product of top three: {top_three_prod}");

    let last_elem = count_vec.len();
    let last_three_prod = count_vec[last_elem - 1].0 * count_vec[last_elem - 2].0 * count_vec[last_elem - 3].0;
    println!("Product of last three: {last_three_prod}");
}