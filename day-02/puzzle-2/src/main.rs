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
    // input has only one line
    let line = lines.first().unwrap();
    let waypoints: Vec<Waypoint> = line.chars().map(|w| {
        Waypoint::from(w)
    }).collect();
    
    let mut wp_counter: HashMap<Waypoint, usize> = HashMap::new();
    waypoints.iter().for_each(|w| {
        wp_counter.entry(w.clone()).and_modify(|counter| *counter += 1).or_insert(1);
    });
    
    let mut current_pos = Waypoint::Red;
    let mut distance = 0;
    
    for _ in 0..waypoints.len() {
        let farthest_waypoint = current_pos.farthest_waypoint(&wp_counter);
        distance += current_pos.distance(&farthest_waypoint);
        wp_counter.entry(farthest_waypoint.clone()).and_modify(|counter| *counter -= 1);
        current_pos = farthest_waypoint;
    }

    distance
}

// red (r), orange (o), yellow (y), green (g), blue (b), and violet (v)
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet
}

impl Waypoint {
    fn from(c: char) -> Self {
        match c {
            'r' => Waypoint::Red,
            'o' => Waypoint::Orange,
            'y' => Waypoint::Yellow,
            'g' => Waypoint::Green,
            'b' => Waypoint::Blue,
            'v' => Waypoint::Violet,
            _ => panic!("Unknown input")
        }
    }
    
    fn as_value(&self) -> usize {
        match self {
            Waypoint::Red => 0,
            Waypoint::Orange => 1,
            Waypoint::Yellow => 2,
            Waypoint::Green => 3,
            Waypoint::Blue => 4,
            Waypoint::Violet => 5
        } 
    }
    
    fn from_value(id: usize) -> Waypoint {
        match id {
            0 => Waypoint::Red,
            1 => Waypoint::Orange,
            2 => Waypoint::Yellow,
            3 => Waypoint::Green,
            4 => Waypoint::Blue,
            5 => Waypoint::Violet,
            _ => panic!("Unsupported value")
        }
    }
    
    fn farthest_waypoint(&self, wp_counter: &HashMap<Waypoint, usize>) -> Waypoint {
        let mut current_id = self.as_value();
        
        // in the worst case, we need 6 probes.
        // try all values starting from self, going down, since this maximize the distance
        for _  in 0..6 {
            let w = Waypoint::from_value(current_id);
            let w_count = *wp_counter.get(&w).unwrap_or(&0);
            if w_count > 0 {
                return  w
            }
            current_id = if current_id == 0 {
                5
            } else {
                current_id - 1
            }
            
        } 
        
        panic!("Cannot find any further valid waypoints")
    }
    
    fn distance(&self, other: &Waypoint) -> usize {
        let s_value = self.as_value();
        let o_value = other.as_value();
        
        let distance = if s_value < o_value {
            o_value - s_value
        } else { 
            // target is "left of" current position.
            // get distance to the right border, then add distance from start to target
            5 - s_value + o_value + 1
        };
        
        distance
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let result = process(&read_file(&String::from("../test-input4")));

        assert_eq!(result, 33);
    }

    #[test]
    fn test_part2() {
        let result = process(&read_file(&String::from("../test-input5")));

        assert_eq!(result, 55);
    }

    #[test]
    fn test_part3() {
        let result = process(&read_file(&String::from("../test-input6")));

        assert_eq!(result, 103);
    }

    #[test]
    fn test_part4() {
        let result = process(&read_file(&String::from("../test-input7")));

        assert_eq!(result, 32);
    }
}
