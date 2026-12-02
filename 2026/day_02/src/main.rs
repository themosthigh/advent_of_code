use std::collections::HashMap;

fn main() {
    let input = include_str!("./input.txt");
    // let input = "vvvvvv";

    let mut moves: Vec<usize> = Vec::new();
    let mut current_pointer = "r";

    let mut helper_map = HashMap::new();

    helper_map.insert("r", "oygbvr");
    helper_map.insert("o", "ygbvro");
    helper_map.insert("y", "gbvroy");
    helper_map.insert("g", "bvroyg");
    helper_map.insert("b", "vroygb");
    helper_map.insert("v", "roygbv");

    let targets: Vec<_> = input.trim().split("").collect();

    for target in targets {
        if target.is_empty() {
            continue;
        }

        // get the path to calculate
        let path = *helper_map.get(current_pointer).unwrap_or(&"");
        println!("{path}");

        let distance = String::from(path).find(target).unwrap_or(0) + 1;

        // update the pointer to its new destination
        moves.push(distance);
        current_pointer = target;

        println!("Current {current_pointer} :: {distance} to {target}");
    }

    let total = moves.iter().copied().reduce(|a, b| a + b).unwrap();

    println!("Part 1 result : {total}");
}
