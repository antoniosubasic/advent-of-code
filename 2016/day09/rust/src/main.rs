use std::fs;

fn main() {
    let input = fs::read_to_string("../input.txt").unwrap();

    let mut length = (0, 0);

    for line in input.lines() {
        let mut char_counts = vec![(1, 1); line.len()];

        let mut i = 0;
        let mut part1_resume_idx = 0;

        while i < line.len() {
            if line.as_bytes()[i] == b'('
                && let Some(close_idx) = line[(i + 1)..].find(')').map(|idx| idx + (i + 1))
                && let Some((a, b)) = line[(i + 1)..close_idx].split_once('x')
                && let (Ok(subsequent_chars), Ok(repeat)) = (a.parse::<usize>(), b.parse::<usize>())
            {
                for counts in &mut char_counts[(close_idx + 1)..=(close_idx + subsequent_chars)] {
                    counts.1 *= repeat;
                    if i >= part1_resume_idx {
                        counts.0 *= repeat;
                    }
                }

                if i >= part1_resume_idx {
                    part1_resume_idx = close_idx + subsequent_chars + 1;
                } else {
                    length.0 += char_counts[i..=close_idx]
                        .iter()
                        .map(|counts| counts.0)
                        .sum::<usize>();
                }

                i = close_idx + 1;
            } else {
                length.0 += char_counts[i].0;
                length.1 += char_counts[i].1;
                i += 1;
            }
        }
    }

    println!("{}\n{}", length.0, length.1);
}
