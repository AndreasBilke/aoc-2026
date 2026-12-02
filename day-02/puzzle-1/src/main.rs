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
    let mut waypoints: Vec<Waypoint> = line.chars().map(|w| {
        Waypoint::from(w)
    }).collect();
    waypoints.insert(0, Waypoint::Red);
    
    waypoints.windows(2).map(|ws| {
        ws[0].distance(&ws[1])
    }).sum()
}

// red (r), orange (o), yellow (y), green (g), blue (b), and violet (v)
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
        let result = process(&read_file(&String::from("../test-input1")));

        assert_eq!(result, 11);
    }

    #[test]
    fn test_part2() {
        let result = process(&read_file(&String::from("../test-input2")));

        assert_eq!(result, 30);
    }

    #[test]
    fn test_part3() {
        let result = process(&read_file(&String::from("../test-input3")));

        assert_eq!(result, 35);
    }
}
