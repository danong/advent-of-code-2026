const PATTERN: &str = "roygbv";
const PROGRAM: &str = include_str!("../../inputs/day02.txt").trim_ascii_end();

fn part_one() {
    let mut prev_idx = 0;
    let mut jumps = 0;
    for curr in PROGRAM.chars() {
        let curr_idx = PATTERN.find(curr).unwrap();
        let diff = (curr_idx + PATTERN.len() - prev_idx) % PATTERN.len();
        jumps += if diff == 0 { PATTERN.len() } else { diff };
        prev_idx = curr_idx;
    }
    println!("{jumps}");
}

fn part_two() {
    // basic idea: sort the program into all Rs first, all Vs second, all Bs third, etc.
    // but instead of actually sorting, we just calculate the distance as if it were sorted.
    let mut counts = [0usize; PATTERN.len()];
    for c in PROGRAM.chars() {
        counts[PATTERN.find(c).unwrap()] += 1;
    }
    // jumping from 1 char to another instance of the same char gives us
    // 6 distance units. the first instance of a new char has a lower score
    // that is computed below.
    // everytime we jump to a different char, we incur a jump penalty.
    // the jump penalty is in the range [0, 5]. Since the jump penalty
    // is cumulative, we only care about the last char we would end on
    // when traversing 'roygbv' in reverse order (starting from r).
    let mut penalty = 0;
    for idx in 1..PATTERN.len() {
        if counts[idx] > 0 {
            penalty = PATTERN.len() - idx;
            break;
        }
    }
    let distance = PROGRAM.len() * 6 - penalty;
    println!("{distance}");
}

fn main() {
    part_two();
}
