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

fn build_next(curr: [bool; 8]) -> [bool; 8] {
	let mut next: [bool; 8] = [false; 8];
	for i in 0..8 {
		let j = if i == 0 { 7 } else { i-1 };
		let k = if i == 7 { 0 } else { i+1 };

		next[i] = rule110([curr[j], curr[i], curr[k]]);
	}
	next
}

fn to_bool(s: &str) -> [bool; 8] {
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
	let start = "*.*..*..";
	println!("{}", start);
	let mut curr = to_bool(start);
	for _ in 0..9 {
		let next = build_next(curr);
		print_row(next);
		curr = next;
	}
}
