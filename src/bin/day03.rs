const INPUT: &str = include_str!("../../inputs/day03.txt");

fn part_one(grid: &[Vec<char>]) -> usize {
    let rows = grid.len();
    let cols = grid[0].len();
    let mut squares = 0;

    for row in 0..rows {
        for col in 0..cols {
            // possible top left corner
            if grid[row][col] == '#' {
                for col2 in col + 1..cols {
                    if grid[row][col2] == '#' {
                        let side_len = col2 - col;
                        if (row + side_len) < rows
                            && grid[row + side_len][col] == '#'
                            && grid[row + side_len][col + side_len] == '#'
                        {
                            squares += 1;
                        }
                    }
                }
            }
        }
    }
    squares
}

fn part_two(grid: &[Vec<char>]) -> usize {
    let rows = grid.len();
    let cols = grid[0].len();
    let mut squares = 0;

    let mut points: Vec<(isize, isize)> = Vec::new();
    for row in 0..rows {
        for col in 0..cols {
            if grid[row][col] == '#' {
                points.push((row as isize, col as isize));
            }
        }
    }

    let is_point = |(r, c): (isize, isize)| {
        grid.get(r as usize).and_then(|row| row.get(c as usize)) == Some(&'#')
    };
    for &(r1, c1) in &points {
        for &(r2, c2) in points.iter().filter(|&&(r, c)| r > r1 && c > c1) {
            let dr = r2 - r1;
            let dc = c2 - c1;
            let c = (r1 + dc, c1 - dr);
            let d = (r2 + dc, c2 - dr);
            if is_point(c) && is_point(d) {
                squares += 1
            }
        }
    }
    squares
}

fn main() {
    println!("day 3");
    let grid: Vec<Vec<char>> = INPUT.lines().map(|line| line.chars().collect()).collect();
    let ans = part_one(&grid) + part_two(&grid);
    println!("{ans}");
}
