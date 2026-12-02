use std::collections::HashMap;
use std::fs::File;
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
	println!("key: {}", key);
	product = product * key;
    }

    let mut small_product = 1;
    for (key, _value) in &pairs[0..3] {
	println!("key: {}", key);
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

    fn test_q2() {
	let (q1_test1, q1_test2) = q1("assets/q1_test_ids.txt".to_string());
	assert_eq!(q1_test1, 186276);
	assert_eq!(q1_test2, 193050);
    }
}

fn q2() {
}

#[cfg(test)]
mod q2_tests {
    use super::*;

    #[test]
    fn test_q2() {
    }
}

fn main() {
    let (q1_1, q1_2) = q1("assets/q1_ids.txt".to_string());
    println!("q1 result: {}, {}", q1_1, q1_2);
}
