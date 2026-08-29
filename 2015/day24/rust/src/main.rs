use std::{cmp::Reverse, fs};

struct DistributionState<'a> {
    packages: &'a [u64],
    target_weight: u64,
    smallest_valid_groupsize: usize,
    smallest_entanglement: u64,
}

impl<'a> DistributionState<'a> {
    fn new(packages: &'a [u64], num_groups: u64) -> Self {
        Self {
            packages,
            target_weight: packages.iter().sum::<u64>() / num_groups,
            smallest_valid_groupsize: usize::MAX,
            smallest_entanglement: u64::MAX,
        }
    }

    fn distribute(
        &mut self,
        next_package_index: usize,
        groupsize: usize,
        weight: u64,
        entanglement: u64,
    ) {
        if weight == self.target_weight {
            if (groupsize, entanglement)
                < (self.smallest_valid_groupsize, self.smallest_entanglement)
            {
                self.smallest_valid_groupsize = groupsize;
                self.smallest_entanglement = entanglement;
            }
        } else if groupsize < self.smallest_valid_groupsize {
            for (i, &package) in self.packages.iter().enumerate().skip(next_package_index) {
                if weight + package <= self.target_weight {
                    self.distribute(
                        i + 1,
                        groupsize + 1,
                        weight + package,
                        entanglement * package,
                    );
                }
            }
        }
    }
}

fn smallest_entanglement(packages: &[u64], num_groups: u64) -> u64 {
    let mut ds = DistributionState::new(packages, num_groups);
    ds.distribute(0, 0, 0, 1);
    ds.smallest_entanglement
}

fn main() {
    let mut packages: Vec<u64> = fs::read_to_string("../input.txt")
        .unwrap()
        .lines()
        .map(|line| line.parse().unwrap())
        .collect();

    packages.sort_unstable_by_key(|&package| Reverse(package));

    println!(
        "{}\n{}",
        smallest_entanglement(&packages, 3),
        smallest_entanglement(&packages, 4)
    );
}
