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

Getting the right function to check that there were only valid characters in a
command line supplied starting string was a little annoying. Google eventually
helped me find the `any()` function, and then it was just a matter of getting
the boolean logic correct. 
