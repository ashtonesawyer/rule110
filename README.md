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
Run this program using `cargo build --release` and `cargo run --release`. 
