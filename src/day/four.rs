pub fn part_one() {
    let input = read_input();
    let data = format_vec_data(&input);
    let total = get_total_instructions(&data);
    println!("Total instructions {total}");
}

pub fn part_two() {
    let input = read_input();
    let data = format_line_data(&input);
    let total = get_instructions(&data);
    println!("Total instructions {total}");
}

fn read_input() -> String {
    std::fs::read_to_string("data/four/input.txt").unwrap()
}

fn format_line_data(data: &str) -> Vec<char> {
    data
        .replace("?", " ")
        .replace("\n", "")
        .trim()
        .chars()
        .collect()
} 

fn format_vec_data(data: &str) -> Vec<Vec<char>> {
    data
        .replace("?", " ")
        .lines()
        .map(|line|
            line
            .trim()
            .chars()
            .collect()
        )
        .collect()
}

fn get_instructions(barcode: &[char]) -> u32 {
    let is_empty = ' ';

    for length in 1..=barcode.len()+1 {
        let chunks: Vec<&[char]> = barcode.chunks(length).collect();

        let mut is_match = true;
        for column in 0..length+1 {
            let mut expected = is_empty;
            
            for chunk in chunks.iter() {
                let value = match chunk.get(column) {
                        Some(c) => *c,
                        None => break,
                };

                if expected != is_empty && value != is_empty && value != expected {
                    is_match = false;
                    break;
                }

                if expected == is_empty && value != is_empty {
                    expected = value;
                }
            }
        }
        if is_match {
                return length as u32;
            }
    }
    0
}


fn get_total_instructions(data: &[Vec<char>]) -> u32 {
    data
        .iter()
        .map(|barcode| 
            get_instructions(&barcode)
        )
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_case::test_case;

    #[test]
    fn test_format_vec_data() {
        let input = String::from("??bg?v??");
        let data = format_vec_data(&input);
        assert_eq!(data, vec![vec!['b', 'g', ' ', 'v']]);
    
    }

    #[test]
    fn test_format_line_data() {
        let input = String::from("\
ro??
?g
");
        let data = format_line_data(&input);
        assert_eq!(data, vec!['r', 'o', ' ', ' ', ' ', 'g']);
    }

    #[test_case("rgbrgbrgbr", 3; "repeating pattern")]
    #[test_case("?rv", 2; "border unknown")]
    #[test_case("o??v???y", 5; "multiple unknowns")]
    #[test_case("??bg?v??", 4; "single unknown")]
    #[test_case("??b?????", 1; "single known")]
    #[test_case("???", 1; "all unknowns")]
    #[test_case("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r", 16; "long")]
    fn test_instructions(input: &str, expected: u32) {
        let input = String::from(input);
        let data = format_vec_data(&input);
        // let total = get_total_instructions(&data);
        let total = get_instructions(&data[0]);
        assert_eq!(total, expected);
    }

    #[test]
    fn test_get_total_instructions() {
        let input = String::from("\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???");
        let data = format_vec_data(&input);
        let total = get_total_instructions(&data);
        assert_eq!(total, 16);
    }
}
