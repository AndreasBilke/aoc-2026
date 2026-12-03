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
    
    let possible_rects = find_possible_up_right_corners(&trees);
    possible_rects.iter().map(|(up_left_corner, up_right_corners)| {
        up_right_corners.iter().map(|&up_right_corner| {
            is_square(&trees, up_left_corner.clone(), up_right_corner)
        }).filter(|&b| b == true).count()
    }).sum()
}

fn is_square(trees: &HashSet<(i32, i32)>, p1: (i32, i32), p2: (i32, i32)) -> bool {
    let diff_vec = (p2.0 - p1.0, p2.1 - p1.1);
    let p3 = (p2.0 - diff_vec.1, p2.1 + diff_vec.0);
    let p4 = (p3.0 - diff_vec.0, p3.1 - diff_vec.1);
    
    let elements = [
        p1, p2,
        p3, p4
    ];
    
    elements.iter().all(|p| {
        trees.contains(p)
    })
}

fn find_possible_up_right_corners(trees: &HashSet<(i32, i32)>) -> HashMap<(i32, i32), Vec<(i32, i32)>> {
    // find for each point (assumed to be up left) a corresponding up right corner
    
    // this can be found in the whole down right quadrant (except where x is equal of both points)
    // store possible up right corners for further processing

    let mut possible_trees: HashMap<(i32, i32), Vec<(i32, i32)>> = HashMap::new();
    
    trees.iter().for_each(|&(t_x, t_y)| {
        let up_right_corners: Vec<(i32, i32)> = trees.iter().filter(|&&(e_x, e_y)| {
            e_y >= t_y && e_x > t_x
        }).map(|p| p.clone()).collect();
        possible_trees.insert((t_x, t_y), up_right_corners);
    });
    
    possible_trees
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let result = process(&read_file(&String::from("../test-input5")));

        assert_eq!(result, 6);
    }

    #[test]
    fn test_part2() {
        let result = process(&read_file(&String::from("../test-input6")));

        assert_eq!(result, 1);
    }


    #[test]
    fn test_part3() {
        let result = process(&read_file(&String::from("../test-input7")));

        assert_eq!(result, 6);
    }
}
