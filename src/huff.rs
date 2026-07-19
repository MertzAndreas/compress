use bitvec::{order::Lsb0, vec::BitVec};
use std::{
    cmp::{Ordering, Reverse},
    collections::{BinaryHeap, HashMap},
};

#[derive(Debug)]
pub enum HuffTree {
    Node {
        frequency: usize,
        left: Box<HuffTree>,
        right: Box<HuffTree>,
    },
    Leaf {
        frequency: usize,
        element: char,
    },
}

impl Ord for HuffTree {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.frequency().cmp(&other.frequency())
    }
}

impl PartialOrd for HuffTree {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for HuffTree {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for HuffTree {}

impl HuffTree {
    fn frequency(&self) -> usize {
        match self {
            HuffTree::Node { frequency, .. } => *frequency,
            HuffTree::Leaf { frequency, .. } => *frequency,
        }
    }

    pub fn new(content: &[u8]) -> Self {
        let mut f_map = HashMap::new();

        content.iter().for_each(|c| {
            f_map.entry(*c as char).and_modify(|x| *x += 1).or_insert(1);
        });

        let mut pq: BinaryHeap<Reverse<HuffTree>> = f_map
            .into_iter()
            .map(|(c, count)| {
                Reverse(HuffTree::Leaf {
                    element: c,
                    frequency: count,
                })
            })
            .collect();

        while pq.len() > 1 {
            let (Some(Reverse(left)), Some(Reverse(right))) = (pq.pop(), pq.pop()) else {
                unreachable!("The loop condition guarantees two items exist");
            };

            pq.push(Reverse(HuffTree::Node {
                frequency: left.frequency() + right.frequency(),
                left: Box::new(left),
                right: Box::new(right),
            }));
        }

        match pq.pop() {
            Some(Reverse(root)) => root,
            None => unreachable!("Should always have one element left"),
        }
    }

    fn frequency_table(&self) -> HashMap<char, BitVec<u8, Lsb0>> {
        let mut ft = HashMap::new();
        let mut prefix = BitVec::new();

        fn traverse(
            ft: &mut HashMap<char, BitVec<u8, Lsb0>>,
            prefix: &mut BitVec<u8, Lsb0>,
            root: &HuffTree,
        ) {
            match root {
                HuffTree::Node { left, right, .. } => {
                    prefix.push(false);
                    traverse(ft, prefix, left);
                    prefix.pop();
                    prefix.push(true);
                    traverse(ft, prefix, right);
                    prefix.pop();
                }
                HuffTree::Leaf { element, .. } => {
                    ft.insert(*element, prefix.clone());
                }
            }
        }
        traverse(&mut ft, &mut prefix, self);

        ft
    }

    // pub fn encode(&self, content: &[u8]) {}
    // pub fn decode(&self, content: &[u8]) {}
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn test_ordering() {
        let n1 = HuffTree::Leaf {
            frequency: 2,
            element: 'a',
        };
        let n2 = HuffTree::Leaf {
            frequency: 3,
            element: 'a',
        };

        assert_eq!(n1.cmp(&n2), Ordering::Less);
    }

    #[test]
    fn test_frequency() {
        let s = String::from("hello");
        let bytes: &[u8] = s.as_bytes();
        let root = HuffTree::new(bytes);
        assert_eq!(root.frequency(), s.len())
    }

    #[test]
    fn test_prefix() {
        let s = String::from("hii");
        let bytes: &[u8] = s.as_bytes();
        let root = HuffTree::new(bytes);
        let ft = root.frequency_table();

        let vec: BitVec<u8, Lsb0> = bitvec![u8, Lsb0; 0];
        assert_eq!(*ft.get(&'h').unwrap(), vec);

        let vec = bitvec![u8, Lsb0; 1];
        assert_eq!(*ft.get(&'i').unwrap(), vec);
    }

    #[test]
    fn test_prefix_count() {
        let s = String::from("This is very long string");
        let bytes: &[u8] = s.as_bytes();
        let root = HuffTree::new(bytes);
        let ft = root.frequency_table();
        let n_uniques: HashSet<u8> = s.bytes().collect();
        assert_eq!(ft.len(), n_uniques.len())
    }

    #[test]
    fn test_prefix_free() {
        let root = HuffTree::new(String::from("This is very long string").as_bytes());
        let ft = root.frequency_table();

        for (char1, v1) in &ft {
            for (char2, v2) in &ft {
                if char1 == char2 {
                    continue;
                }

                assert!(
                    !v1.starts_with(v2),
                    "Prefix property violated! Code for '{:?}' ({}) is a prefix of '{:?}' ({})",
                    char2,
                    v2,
                    char1,
                    v1
                );
            }
        }
    }

    #[test]
    fn test_expected_tree() {
        let s = String::from("hii");
        let bytes: &[u8] = s.as_bytes();
        let root = HuffTree::new(bytes);

        let h = HuffTree::Leaf {
            frequency: 1,
            element: 'h',
        };
        let i = HuffTree::Leaf {
            frequency: 2,
            element: 'i',
        };

        let expected = HuffTree::Node {
            frequency: 3,
            left: Box::new(h),
            right: Box::new(i),
        };

        assert_eq!(root, expected)
    }

    #[test]
    #[should_panic]
    fn test_empty_panics() {
        let s = String::from("");
        let bytes: &[u8] = s.as_bytes();
        HuffTree::new(bytes);
    }
}
