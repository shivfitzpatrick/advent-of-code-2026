use std::collections::HashMap;
use std::fs::{File, read_to_string};
use std::io::{BufRead, BufReader, Error, Lines};

fn read_lines(path: String) -> Result<Lines<BufReader<File>>, Error> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    Ok(reader.lines())
}

fn q1_ids(path: String) -> Result<Vec<i32>, Error> {
    let mut ids = Vec::new();


    for line in read_lines(path)? {
	match line?.parse::<i32>() {
	    Ok(text) => ids.push(text),
	    Err(_err) => {}
	}
    }

    Ok(ids)
}

fn q1(path: String) -> (i32, i32) {
    let mut id_map: HashMap<i32, i32> = HashMap::new();
    for id in q1_ids(path).unwrap() {
	if id_map.contains_key(&id) {
	    let prev = id_map.get(&id).unwrap();
	    id_map.insert(id, prev + 1);
	} else {
	    id_map.insert(id, 1);
	}
    }

    let mut pairs = Vec::new();
    for (key, value) in id_map {
	pairs.push((key, value));
    }

    pairs.sort_by_key(|pair| {
	let (_key, value) = pair.clone();
	value
    });

    let mut product = 1;

    for (key, _value) in &pairs[pairs.len() - 3..pairs.len()] {
	product = product * key;
    }

    let mut small_product = 1;
    for (key, _value) in &pairs[0..3] {
	small_product = small_product * key;
    }

    (product, small_product)
}

#[cfg(test)]
mod q1_tests {
    use super::*;

    #[test]
    fn test_q1() {
	let (q1_test1, q1_test2) = q1("assets/q1_test_ids.txt".to_string());
	assert_eq!(q1_test1, 186276);
	assert_eq!(q1_test2, 193050);
    }
}

fn get_roygbv_map() -> (HashMap<char, i32>, i32) {
    let sequence = "roygbv";
    let mut sequence_map = HashMap::new();
    let mut i = 0;
    for letter in sequence.chars() {
	sequence_map.insert(letter, i);
	i += 1;
    }

    (sequence_map, sequence.len() as i32)
}

fn q2(input: String) -> i32 {
    let (map, len) = get_roygbv_map();

    let mut sum: i32 = 0;
    let mut current = 0;

    for letter in input.chars() {
	let next = match map.get(&letter) {
	    Some(value) => value,
	    None => {
		continue
	    },
	};

	if *next == current {
	    sum += len;
	} else if *next < current {
	    sum += (len - current) + *next;
	} else {
	    sum += *next - current;
	}

	current = *next;
    }

    sum
}

fn q2_part2(input: String) -> i32 {
    let (map, len) = get_roygbv_map();

    let letters = input.chars();
    let mut current = 0;

    let mut waypoint_map: HashMap<i32, i32> = HashMap::new();
    for letter in letters {
	let next = match map.get(&letter) {
	    Some(value) => value,
	    None => {
		continue
	    },
	};

	waypoint_map.insert(*next, match waypoint_map.get(next) {
	    Some(value) => value + 1,
	    None => {
		1
	    },
	});
    }

    let mut sum = 0;

    while waypoint_map.values().sum::<i32>() > 0 {
     	for i in 0..len {
     	    let mut next = current - i;
     	    if next < 0 {
     		next += len;
     	    }

	    match waypoint_map.get(&next) {
		Some(count) => {
		    current = next;
		    sum += len - i;
		    if *count == 1 {
			waypoint_map.remove(&next);
		    } else {
			waypoint_map.insert(next, *count - 1);
		    }

		    break
		},
		None => continue,
	    }

     	}
    }

    sum
}

#[cfg(test)]
mod q2_tests {
    use super::*;

    #[test]
    fn test_q2() {
	let value = q2("obbvb".to_string());
	assert_eq!(value, 16);

	let value = q2("roygbv".to_string());
	assert_eq!(value, 11);

	let value = q2("vbgyor".to_string());
	assert_eq!(value, 30);

	let value = q2("vvvvvv".to_string());
	assert_eq!(value, 35);
    }

    #[test]
    fn test_q2_part2_ex1() {
	let value = q2_part2("rybryb".to_string());
	assert_eq!(value, 32);
    }

    #[test]
    fn test_q2_part2_ex2() {
	let value = q2_part2("vrvbvg".to_string());
	assert_eq!(value, 33);
    }

    #[test]
    fn test_q2_part2_ex3() {
	let value = q2_part2("groovyyoyo".to_string());
	assert_eq!(value, 55);
    }

    #[test]
    fn test_q2_part2_ex4() {
	let value = q2_part2("roygbvroygbvroygbv".to_string());
	assert_eq!(value, 103);
    }
}

fn main() {
    let (q1_1, q1_2) = q1("assets/q1_ids.txt".to_string());
    println!("q1 result: {}, {}", q1_1, q1_2);

    let result = q2(read_to_string("assets/q2_input.txt").unwrap());
    println!("q2 result: {}", result);

    let result = q2_part2(read_to_string("assets/q2_input.txt").unwrap());
    println!("q2 part2 result: {}", result);
}
