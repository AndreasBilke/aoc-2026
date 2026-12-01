use std::collections::HashMap;
use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        panic!("Not enough command line arguments");
    }

    let input = &args[1];
    let lines = read_file(input);
    let result = process(&lines);

    println!("Result is {}", result);
}

pub fn read_file(file_name: &String) -> Vec<String> {
    let lines = fs::read_to_string(file_name)
        .expect("Could not read file");

    let lines: Vec<String> = lines
        .trim()
        .split('\n')
        .map(String::from)
        .collect();

    lines
}

pub fn process(lines: &Vec<String>) -> usize {
    let mut items: HashMap<usize, usize> = HashMap::new();
    
    lines.iter().map(|l| {
        l.parse::<usize>().unwrap()
    }).for_each(|id| {
        items.entry(id).and_modify(|id_count| *id_count += 1).or_insert(1);
    });
    
    let mut id_count: Vec<(usize, usize)> = items.into_iter().collect();
    id_count.sort_by(|entry1, entry2| {
        entry2.1.cmp(&entry1.1) // order DESC
    });
    
    id_count.iter().take(3).map(|e| e.0).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part() {
        let result = process(&read_file(&String::from("../test-input")));

        assert_eq!(result, 186276);
    }
}
