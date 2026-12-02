use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::io;

const CMD_COUNT: i32 = 6;

fn cmd_to_pos(c: u8) -> i32 {
    match c {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => 0,
    }
}

fn part1(cmds: Vec<u8>) -> i32 {
    let mut curr: i32 = 0;
    let mut dist: i32 = 0;
    for c in cmds {
        let next = cmd_to_pos(c);
        let mut curr_dist = (CMD_COUNT + next - curr) % CMD_COUNT;
        dist += if curr_dist != 0 { curr_dist } else { CMD_COUNT };
        curr = next
    }
    dist
}

fn part2(cmds: Vec<u8>) -> i32 {
    let mut counts = HashMap::new();
    for c in cmds {
        *counts.entry(c).or_insert(0) += 1;
    }
    println!("{:?}", counts);

    let mut dist: i32 = 1;
    let mut sub: i32 = 0;
    for c in vec!['r', 'v', 'b', 'g', 'y', 'o'] {
        let count = counts.entry(c as u8).or_insert(0);
        if *count > 0 {
            dist -= sub + 1;
            sub = 0;
        } else {
            sub += 1;
        }
        dist += &*count * CMD_COUNT;
    }

    dist
}

fn main() -> Result<(), Box<dyn Error>> {
    let content = fs::read_to_string("2/in.txt")?;
    let cmds: Vec<u8> = content.into_bytes();

    let dist = part2(cmds);

    println!("{}", dist);

    Ok(())
}
