fn print_row(bits: [bool; 8]) {
	todo!()	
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
		let mut j = i - 1;
		let mut k = i + 1;

		if j < 0 {
			j += 8;
		}
		if k > 7 {
			k -= 7;
		}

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
	let bstart = to_bool(start);
	let next = build_next(bstart);
	print_row(next);
}
