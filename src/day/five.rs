use std::collections::HashSet;
use std::fmt::Debug;

pub fn part_one() {
    let input = get_input();
    let buttons = get_buttons(&input);
    let result = get_result_depth(&buttons);
    println!("Result: {}", result);
}

pub fn part_two() {
    let input = get_input();
    let buttons = get_buttons(&input);
    let result = get_results_rec(&buttons);
    println!("Result: {}", result);
}

fn get_input() -> String {
    String::from("[*8] [8] [oct] [/2] [*9] [1->9] [0->9] [bksp] [2]")
}

trait Button: Debug { 
    fn execute(&self, input: &str) -> String;
}

#[derive(Debug)]
struct PushButton {
    value: String,
}

impl PushButton {
    fn new(raw: String) -> PushButton {
        PushButton { value: raw }
    }
}

impl Button for PushButton {
    fn execute(&self, input: &str) -> String {
        if input == "0" {
            return self.value.clone();
        } else {
            return format!("{}{}", input, self.value);
        }
    }
}

#[derive(Debug)]
struct MultiplyButton {
    value: String,
}

impl MultiplyButton {
    fn new(raw: String) -> MultiplyButton {
        let value = raw.replace("*", "");
        MultiplyButton { value }
    }
}

impl Button for MultiplyButton {
    fn execute(&self, input: &str) -> String {
        let v = input.parse::<u32>().unwrap();
        let factor = self.value.parse::<u32>().unwrap();
        format!("{}", v * factor)
    }
}

#[derive(Debug)]
struct DivideButton {
    value: String,
}

impl DivideButton {
    fn new(raw: String) -> DivideButton {
        let value = raw.replace("/", "");
        DivideButton { value }
    }
}

impl Button for DivideButton {
    fn execute(&self, input: &str) -> String {
        let v = input.parse::<u32>().unwrap();
        let divisor = self.value.parse::<u32>().unwrap();
        format!("{}", v / divisor)
    }
}

#[derive(Debug)]
struct ReplaceButton {
    old: String,
    new: String,
}

impl ReplaceButton {
    fn new(raw: String) -> ReplaceButton {
        let parts: Vec<&str> = raw.split("->").collect();
        ReplaceButton { old: parts[0].to_string(), new: parts[1].to_string() }
    }
}

impl Button for ReplaceButton {
    fn execute(&self, input: &str) -> String {
        input.replace(&self.old, &self.new)
    }
}

#[derive(Debug)]
struct OctButton {}

impl Button for OctButton {
    fn execute(&self, input: &str) -> String {
        let v = input.parse::<u32>().unwrap();
        format!("{v:o}")
    }
}

#[derive(Debug)]
struct BkspButton {}

impl Button for BkspButton {
    fn execute(&self, input: &str) -> String {
        if input.len() < 2 {
            return String::from("0");
        } else {
            let mut clone = input.to_string();
            clone.pop();
            return clone;
        }
    }
}

fn get_buttons(raw: &str) -> Vec<Box<dyn Button>> {
    let elems = raw
        .split_whitespace()
        .map(|s| 
            s
            .replace("[", "")
            .replace("]", "")
        );

    let mut buttons: Vec<Box<dyn Button>> = Vec::new();
    for elem in elems {
        if elem.starts_with("*") {
            buttons.push(Box::new(MultiplyButton::new(elem)));
        } else if elem.starts_with("/") {
            buttons.push(Box::new(DivideButton::new(elem)));
        } else if elem.contains("->") {
            buttons.push(Box::new(ReplaceButton::new(elem)));
        } else if elem == "oct" {
            buttons.push(Box::new(OctButton{}));
        } else if elem == "bksp" {
            buttons.push(Box::new(BkspButton{}));
        } else {
            buttons.push(Box::new(PushButton::new(elem)));
        }
    } 
    buttons

}

fn get_result_depth(options: &[Box<dyn Button>]) ->  u32 {
    let mut result = HashSet::new();

    for o1 in options {
        let res1 = o1.execute("0");
        result.insert(res1.clone());
        
        for o2 in options {
            let res2 = o2.execute(&res1);
            result.insert(res2.clone());
            
            for o3 in options {
                let res3 = o3.execute(&res2);
                result.insert(res3.clone());
            }
        }
    }

    result
        .iter()
        .map(|s| s.parse::<u32>().unwrap())
        .sum()
}

fn get_results_rec(buttons: &[Box<dyn Button>]) -> u32 {

    let mut results = HashSet::new();

    fn execute(buttons: &[Box<dyn Button>], current: &str, results: &mut HashSet<String>) {
        for button in buttons {
            let result = button.execute(current);
            if result.chars().count() > 4 || results.contains(&result) {
                continue;
            }

            results.insert(result.clone());
            execute(buttons, &result, results);
        }
    }

    execute(buttons, "0", &mut results);
    
    results.iter()
        .map(|s| s.parse::<u32>().unwrap())
        .sum()
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_buttons() {
        let raw = "[*2] [/3] [oct] [bksp]";
        let buttons = get_buttons(raw);
        assert_eq!(buttons.len(), 4);
    }

    #[test]
    fn test_get_result_depth() {
        let raw = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let buttons = get_buttons(raw);
        let result = get_result_depth(&buttons);
        assert_eq!(result, 4268);
    }

    #[test]
    fn test_get_result_rec() {
        let raw = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let buttons = get_buttons(raw);
        let result = get_results_rec(&buttons);
        assert_eq!(result, 35332647);
    }
}