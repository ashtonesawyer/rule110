//! This is a program to visually represent rule110 cellular automation

#[test]
fn to_array() {
    assert!([true, false, true, false, false, true, false, false] == to_bool("*.*..*.."));
    assert!([false, true, false, true, true, false, true, true] == to_bool(".*.**.**"));
}

#[test]
fn build_example() {
    assert!(
        [true, true, true, false, true, true, false, true]
            == build_next([true, false, true, false, false, true, false, false])
    );
}

/// Convert a boolean array to a string and print it
/// Assumes the characters are only `*` and `.`
fn print_row(bits: [bool; 8]) {
    let mut s: String = "".to_string();
    for bit in bits {
        if bit {
            s.push('*');
        } else {
            s.push('.');
        }
    }
    println!("{}", s);
}

/// Take a boolean array and return true/false based on rule 110
fn rule110(bits: [bool; 3]) -> bool {
    match (bits[0], bits[1], bits[2]) {
        (true, true, true) => false,
        (true, true, false) => true,
        (true, false, true) => true,
        (true, false, false) => false,
        (false, true, true) => true,
        (false, true, false) => true,
        (false, false, true) => true,
        (false, false, false) => false,
    }
}

/// Build the following row based on the passed in boolean array
fn build_next(curr: [bool; 8]) -> [bool; 8] {
    let mut next: [bool; 8] = [false; 8];
    for i in 0..8 {
        let j = if i == 0 { 7 } else { i - 1 };
        let k = if i == 7 { 0 } else { i + 1 };

        next[i] = rule110([curr[j], curr[i], curr[k]]);
    }
    next
}

/// Convert a string of `*`s and `.`s to a boolean array
/// This function assumes that the provided string is valid input
/// That means:
/// - length == 8
/// - Only preset characters are `*` and `.`
fn to_bool(s: String) -> [bool; 8] {
    let mut bools: [bool; 8] = [false; 8];
    let mut i = 0;
    for c in s.chars() {
        if c == '*' {
            bools[i] = true
        }
        i += 1;
    }
    bools
}

fn main() {
    let arg = std::env::args().nth(1);
    let start = match arg {
        None => "*.*..*..".to_string(),
        Some(arg) => {
            if arg.len() == 8 {
                arg
            } else {
                panic!("Agument must be 8 characters long")
            }
        }
    };

    let invalid: bool = start.chars().any(|c| c != '*' && c != '.');
    if invalid {
        panic!("Input should only contain the characters * and .");
    }

    println!("{}", valid);
    println!("{}", start);
    let mut curr = to_bool(start);
    for _ in 0..9 {
        let next = build_next(curr);
        print_row(next);
        curr = next;
    }
}
