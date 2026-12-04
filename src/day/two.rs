use std::collections::HashMap;

const ORDER: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn run() {
    let data = input();
    let combinations = build_combinations();
    let distance = get_distance(&data, &combinations);
    println!("Distance is {distance}");

    let preferences = build_preferences();
    let longest = get_longest_distance(&data, &preferences, &combinations);
    match longest {
        Some(longest) => println!("Longest distance {longest}"),
        None => println!("could not get longest distance"), 
    };
}


fn input() -> String {
    //String::from("roygbvroygbvroygbv")
    String::from("ryyrvrbobvovorobrvvobbororboyvvrbobroboborovboryroyorrooorbborboboyooovrrorovrvbrrryooooorrbrorrrybyrrvyrbborooroooryboyvvybybrbrovyrrrobbrbyybrrvrrryovrovyyvyrrborobrvrobryyrborvovrrrroorrrvryryrryyovbvyboybvoorrbybbrvrbvooyoybborbybvboooorvoyrybrbbrrbbryobrrbrrbrrrooyrrrovvrbrrrbrobrobboyrrrbrororbvrrybvoyovyvbbbrooyvbrrooboobrbrbrborrrryrvborboororryvbrrbrrrbbyobbrryoovbbbyoobbryboobrrrborbbrorvyybvborvoorobrbyrrvbyorybbvbyobboryoorrbvorvbbbyvoryorybrbroobrorryyyroorbovbybrrbrrobbbbvorovryrovbrrrrybrorbryboorvboyrvoorrrbrbvovbbvrvrororobbbrrvroooyobvooyvrbrroyrrroryvrbboyrrvorooorybbyvorrorobbrorbborrbbbbvovryvbvbvvooybbboyyrbrvyvrroobobroyoorroyroovoobborrobyroobrboroooovoobbbvrorrrovrbrybbvbyobyrbbybrbyoroyobbbrvrvyrrobyoobrorvyoroborrorroryoyboyvooobbobyvvbyrbrrbbbrroroyrorbvororrooybobroobrrbbrrorbrboobrbobbrboyvvboooryrorvrvrbrbovrrrrbvrorrooroobyoobbyboryrvryrbbrorybyoooorbrrbobbyooryborybvbybrovobroyyovvvrvoyrovryvroybrvvyroyboooybooyorrorbrobobvoyoobyryyryvoobovbyybovybovoryrorrvrorrybyybrrboo")
}

fn format_input(data: &str) -> HashMap<char, u32> {
    let mut counts = HashMap::new();

    for color in data.chars() {
        let count = counts.entry(color).or_insert(0);
        *count += 1;
    }
    println!("Counts are {counts:?}");
    counts
}

fn build_combinations() -> HashMap<(char, char), u32> {
    let mut combinations = HashMap::new();
    let total = ORDER.len();
    
    for (i, this) in ORDER.iter().enumerate() {
        for (j, other) in ORDER.iter().enumerate() {
            let distance; 
            if i == j {
                distance = total;
            } else if i < j {
                distance = j - i;
            } else {
                distance = total - i + j;
            }
            let distance = distance as u32;
            combinations.insert((*this, *other), distance);
        }
    }
    //println!("Combinations {combinations:?}");
    combinations
}

fn build_preferences() -> HashMap<char, Vec<char>> {
    let mut preferences = HashMap::new();
    
    for (idx, this) in ORDER.iter().enumerate() {
        let mut other = ORDER.to_vec();
        other[..=idx].reverse();
        other[idx + 1..].reverse();
        
        preferences.insert(*this, other);
    }
    println!("Sorted order per color {preferences:?}");
    preferences
}

fn get_distance(data: &str, combinations: &HashMap<(char, char), u32>) -> u32 {
    data
        .chars()
        .scan('r', |last , next| {
            let distance = combinations[&(*last, next)];
            *last = next;
            Some(distance)
        })
        .sum()
}

fn get_longest_distance(orig: &str, preferences: &HashMap<char, Vec<char>>, combinations: &HashMap<(char, char), u32>) -> Option<u32> {
    let mut data = format_input(orig);
    let mut last = 'r';  // we always start at red
    let mut distance = 0;
    // let mut new_order = String::new();

    for _ in 0..orig.len() {
        for pref in preferences[&last].iter() {
            let count = match data.get(pref) {
                Some(count) => count,
                None => continue,
            };
            if *count > 0 {
                distance += combinations[&(last, *pref)];
                // new_order.push(*pref);

                data.insert(*pref, data[pref] - 1);
                last = *pref;
                break;
            };
        };
    };
    // println!("data after: {data:?}");
    // println!("New Order: {new_order}");
    Some(distance)
}
