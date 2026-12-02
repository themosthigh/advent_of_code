use std::collections::HashMap;

fn main() {
    let file = include_str!("./input.txt");

    let mut accumulator: HashMap<i32, usize> = HashMap::new();

    for line in file.split("\n") {
        match String::from(line).parse::<i32>() {
            Ok(serial) => {
                accumulator
                    .entry(serial)
                    .and_modify(|acc| *acc += 1)
                    .or_insert(1);
            }
            Err(_) => {}
        }
    }

    let mut sorted_acc: Vec<_> = accumulator.iter().collect();

    // Part 1 (most common)
    sorted_acc.sort_by(|a, b| b.1.cmp(a.1));
    println!("Part 1 is {}", get_product(&sorted_acc));

    // Part 1 (least common)
    sorted_acc.sort_by(|a, b| a.1.cmp(b.1));
    println!("Part 2 is {}", get_product(&sorted_acc));
}

fn get_product(nums: &Vec<(&i32, &usize)>) -> i32 {
    let sliced: Vec<_> = nums[0..3].iter().map(|a| *a.0).collect();
    let product: i32 = sliced.iter().copied().reduce(|acc, e| acc * e).unwrap_or(0);

    product
}
