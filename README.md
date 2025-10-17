# Rule 110
Ashton Sawyer

## Program
This is a program to create an ASCII rendering of the Rule 110 cellular 
automation. We start with a random row of bits, where `*` is 1 and `.` is 0. 

For the basic use of this program, we start with the following:
```
*.*..*..
```

To generate the next row, we take 3 bits at a time (wrapping around if a 
boundry is hit) and use the following rules to generate the resulting bit:
```
111 → 0
110 → 1
101 → 1
100 → 0
011 → 1
010 → 1
001 → 1
000 → 0
```

This starting case generates the following row:
```
row2[0] = rule110( row1[7], row1[0], row1[1]) = rule110(0, 1, 0) = 1
row2[1] = rule110( row1[0], row1[1], row1[2]) = rule110(1, 0, 1) = 1
row2[2] = rule110( row1[1], row1[2], row1[3]) = rule110(0, 1, 0) = 1
...
row2[7] = rule110( row1[6], row1[7], row1[0]) = rule110(0, 0, 1) = 1

row2 = ***.**.*
```

### Use
To run the basic version of this program, build with `cargo build --release`
and run it with `cargo run --release`. This will run the program with the 
starting string found above. 

Optionally, you can supply your own 8 character string to start with as a 
command line argument. For example:
```
 $ cargo run --release ..*..*..
..*..*..
.**.**..
******..
*....*.*
*...****
*..**...
*.***..*
***.*.**
..*****.
.**...*.
```

## Dev Notes
This program came together much faster than I expected. Unless I sorely 
misunderstand how Rule 110 is supposed to work, I was able to get the basic
version up and running in a little over an hour. Below are the few sticking
points I came up against.

Also kudos to clippy for telling me about `.enumerate()`, that was pretty cool.

### Rule 110 Wrap Around
This is what I originally had for handing the wrap around:
```rust
for i in 0..8 {
	let mut j = i - 1;
	let mut k = i + 1;

	if j < 0 {
		j += 8;
	}
	if k > 7 {
		k -= 7;
	}

	...
}
```
This didn't work because indexing is done with `usize` types, so `j` cannot
be less than 0. When running the code, it paniced because of overflow. I could
have used the `as` keyword to try and cast it, but then I would have had to
cast it back in order to use it in my `rule110()` function. The cleaner 
solution was to just use if/else to initialize `j` and `k`. 

### Input Character Validation
Getting the right function to check that there were only valid characters in a
command line supplied starting string was a little annoying. Google eventually
helped me find the `any()` function, and then it was just a matter of getting
the boolean logic correct. 

Originally, I wanted a variable called `valid` that would be false if there was
an invalid character in the string. In order to get that to work, though, I 
needed the following:
```rust
let valid = !start.chars().any(|c| c != '*' && c != '.');
if !valid { 
	panic!()
}
```

I couldn't do `let valid = start.chars().any(|c| c == '*' || c == '.');` 
because `any()` returns if *any* of the characters meet the requirement, which
means that as long as there was a single * or . in the entire string, it would 
be true. To lessen the ammount of nots, and thereby hopefully make it more
readable, I changed the name of the variable to `invalid`. 
