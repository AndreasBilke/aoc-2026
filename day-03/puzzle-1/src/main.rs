use std::collections::{HashMap, HashSet};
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
    let mut trees: HashSet<(i32, i32)> = HashSet::new();
    
    lines.iter().enumerate().for_each(|(row, line)| {
       line.chars().enumerate().for_each(|(column, item)| {
           match item {
               '#' => {
                   trees.insert((column as i32, row as i32));
               },
               '.' => { }, // noop
               _ => panic!("Unknown symbol")
           }
       });
    });
    
    let possible_rects = find_possible_rects(&trees);
    possible_rects.iter().map(|(tree, distances)| {
        distances.iter().map(|&d| {
            is_square(&trees, tree.clone(), d)
        }).filter(|&b| b == true).count()
    }).sum()
}

fn is_square(trees: &HashSet<(i32, i32)>, tree: (i32, i32), distance: i32) -> bool {
    let elements = [
        tree.clone(), (tree.0 + distance, tree.1),
        (tree.0, tree.1 + distance), (tree.0 + distance, tree.1 + distance)  
    ];
    
    elements.iter().all(|p| {
        trees.contains(p)
    })
}

fn find_possible_rects(trees: &HashSet<(i32, i32)>) -> HashMap<(i32, i32), Vec<i32>> {
    // find for each tree a possible square size by looking
    // in each row for trees (right of it)
    // save the tree + the corresponding distances in the map

    let mut possible_trees: HashMap<(i32, i32), Vec<i32>> = HashMap::new();
    trees.iter().for_each(|&(t_x, t_y)| {
        let distances: Vec<i32> = trees.iter().filter(|&&(e_x, e_y)| {
            t_y == e_y && e_x > t_x
        }).map(|&(e_x, _)| {
            e_x - t_x
        }).collect();
        possible_trees.insert((t_x, t_y), distances);
    });
    
    possible_trees
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let result = process(&read_file(&String::from("../test-input1")));

        assert_eq!(result, 1);
    }

    #[test]
    fn test_part2() {
        let result = process(&read_file(&String::from("../test-input2")));

        assert_eq!(result, 1);
    }

    #[test]
    fn test_part3() {
        let result = process(&read_file(&String::from("../test-input3")));

        assert_eq!(result, 1);
    }

    #[test]
    fn test_part4() {
        let result = process(&read_file(&String::from("../test-input4")));

        assert_eq!(result, 5);
    }
}
