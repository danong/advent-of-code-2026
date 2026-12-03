fn main() {
    println!("Day 1");
    let input = include_str!("../../inputs/day01.txt");

    // get counts
    let mut counts = [0usize; 1000];
    for line in input.lines() {
        if let Ok(num) = line.trim().parse::<usize>() {
            counts[num] += 1;
        }
    }
    let mut buckets = vec![Vec::new(); input.len()];
    for (num, &freq) in counts.iter().enumerate() {
        if freq > 0 {
            buckets[freq].push(num);
        }
    }
    let mut res = Vec::with_capacity(3);
    for bucket in buckets.into_iter().rev() {
        // remove .rev() for part 2
        for num in bucket {
            res.push(num);
            if res.len() == 3 {
                println!("{}", res.iter().product::<usize>());
                return;
            }
        }
    }
}
