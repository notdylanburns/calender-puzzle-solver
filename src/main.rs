mod board;

use crate::board::{Board, Day, Mask, Month, Shape, Weekday};
use std::collections::{HashMap, HashSet};
use std::ops::BitOr;

#[derive(Debug, Default)]
struct Cache {
    cache: HashSet<(u64, u16)>,
    cache_queries: usize,
    cache_hits: usize,
    positions_eliminated: usize,
    unique_states_explored: usize,
    wins_found: usize,
}

impl Cache {
    fn insert(&mut self, bitmap: u64, shapes: impl Iterator<Item = Shape>) {
        let shapes = shapes.map(|x| x as u16).fold(0, u16::bitor);
        self.cache.insert((bitmap, shapes));
    }

    fn get(&mut self, bitmap: u64, shapes: impl Iterator<Item = Shape>) -> bool {
        let shapes = shapes.map(|x| x as u16).fold(0, u16::bitor);
        self.cache_queries += 1;
        if self.cache.contains(&(bitmap, shapes)) {
            self.cache_hits += 1;
            true
        } else {
            false
        }
    }
}

impl std::fmt::Display for Cache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "unique_states_explored: {}", self.unique_states_explored)?;
        writeln!(f, "cache_size: {}", self.cache.len())?;
        writeln!(f, "cache_queries: {}", self.cache_queries)?;
        writeln!(f, "cache_hits: {}", self.cache_hits)?;
        writeln!(f, "positions_eliminated: {}", self.positions_eliminated)?;
        writeln!(f, "wins_found: {}", self.wins_found)?;

        Ok(())
    }
}

fn print_mask(mask: u64) {
    mask.reverse_bits()
        .to_be_bytes()
        .into_iter()
        .for_each(|w| println!("{w:08b}"));

    println!();
}

fn get_border_mask(mask: u64) -> u64 {
    let mut result = 0;
    for row in 0..8 {
        for col in 0..8 {
            let i = row * 8 + col;
            if mask & (1 << i) == 0 {
                continue;
            }

            if row > 0 {
                result |= 1 << (i - 8);
            }

            if col > 0 {
                result |= 1 << (i - 1);
            }

            if row < 7 {
                result |= 1 << (i + 8);
            }

            if col < 7 {
                result |= 1 << (i + 1);
            }
        }
    }

    result & !mask
}

fn shift_2d(mask: u64, x: i8, y: i8) -> u64 {
    assert!(0 <= x.abs() && x.abs() < 8);
    assert!(0 <= y.abs() && y.abs() < 8);

    // println!("x: {x}, y: {y}");
    // println!("x-mask:");

    let result = if x < 0 {
        // print_mask(
        //     0x0101_0101_0101_0101 *
        //     (2u64.pow((8 + x) as u32) - 1)
        // );
        (mask >> -x) & (0x0101_0101_0101_0101 * (2u64.pow((8 + x) as u32) - 1))
    } else if x == 0 {
        mask
    } else {
        // print_mask(
        //     0x0101_0101_0101_0101 *
        //     (256 - 2u64.pow(x as u32))
        // );
        (mask << x) & (0x0101_0101_0101_0101 * (256 - 2u64.pow(x as u32)))
    };

    // let result = if y < 0 {
    //     result >> (-y * 8)
    // } else {
    //     result << (y * 8)
    // };
    //
    // print_mask(result);

    if y < 0 {
        result >> (-y * 8)
    } else {
        result << (y * 8)
    }
}

fn search(
    board: Board,
    moves: &mut HashMap<Shape, Box<[Mask]>>,
    cache: &mut Cache,
    count: usize,
    precomputed: &Precomputed,
) {
    if board.is_done() {
        if cache.get(board.bitmap(), std::iter::empty()) {
            return;
        }

        cache.wins_found += 1;
        cache.insert(board.bitmap(), std::iter::empty());
        println!("{board:#}\n");
        return;
    };

    let shapes = moves.keys().copied().collect::<Box<[_]>>();

    cache.unique_states_explored += 1;

    if cache.unique_states_explored % 10000 == 0 && count < 2 {
        println!("{cache}");
        println!("{board:#}\n");
    };

    for &shape in shapes.iter() {
        let masks = moves.remove(&shape).expect("shape must be valid move");

        for y in 0..8 {
            for x in 0..7 {
                for mask in masks.iter() {
                    let Some(board) = board.add_shape(y, x, shape, *mask) else {
                        continue;
                    };

                    if cache.get(board.bitmap(), moves.keys().copied()) {
                        continue;
                    }

                    if !precomputed.is_valid_position(&board) {
                        cache.positions_eliminated += 1;
                        cache.insert(board.bitmap(), moves.keys().copied());
                        continue;
                    }

                    search(
                        board, 
                        moves, 
                        cache, 
                        count,
                        precomputed,
                    );

                    if count > 0 && cache.wins_found == count {
                        return;
                    }
                }
            }
        }

        moves.insert(shape, masks);
    }

    cache.insert(board.bitmap(), shapes.into_iter());
}

struct Precomputed {
    pub exclusion_masks: Box<[(u64, u64)]>,
}

impl Precomputed {
    fn new() -> Self {
        Self {
            exclusion_masks: Self::get_exclusion_masks(),
        }
    }

    fn get_exclusion_masks() -> Box<[(u64, u64)]> {
        let masks = [
            Mask::new([[true, true, true], [false, true, false]]),
            Mask::new([[true, true], [true, true]]),
            Mask::new([[true, true], [true, false]]),
            Mask::new([[true, true, true]]),
            Mask::new([[true, true]]),
            Mask::new([[true]]),
        ];

        masks
            .into_iter()
            .flat_map(Mask::get_permutations)
            .map(|m| (m.dim(), Board::get_mask_bits(1, 1, m).unwrap()))
            .map(|(dim, m)| (dim, m, get_border_mask(m)))
            .flat_map(|((w, h), m, b)| {
                (-1..(8 - h as i8)).flat_map(move |y| {
                    (-1..(7 - w as i8)).map(move |x| (shift_2d(m, x, y), shift_2d(b, x, y)))
                })
            })
            .collect()
    }

    fn is_valid_position(&self, board: &Board) -> bool {
        let bitmap = !board.bitmap();

        for (mask, border_mask) in self.exclusion_masks.iter().copied() {
            // filled spaces are 0, empty spaces are 1
            if bitmap & border_mask > 0 {
                continue;
            }

            // if any space is empty
            if bitmap & mask > 0 {
                return false;
            }
        }

        true
    }
}

fn main() {
    let mut moves = [
        Shape::FPentomino,
        Shape::ITetromino,
        Shape::LPentomino,
        Shape::LTetromino,
        Shape::PPentomino,
        Shape::SPentomino,
        Shape::STetromino,
        Shape::TPentomino,
        Shape::UPentomino,
        Shape::VPentomino,
    ]
    .into_iter()
    .map(|shape| (shape, shape.get_masks().collect::<Box<[_]>>()))
    .collect::<HashMap<Shape, Box<[Mask]>>>();

    let board = Board::new(Weekday::Thu, Day::new(25).unwrap(), Month::Dec);

    let bitmap = board.bitmap();
    for y in 0..8 {
        let shift = y * 8;
        let bits = (bitmap & (0b0111_1111 << shift)) >> shift;
    }

    let mut cache = Cache::default();
    search(board, &mut moves, &mut cache, 1, &Precomputed::new());

    println!("{cache}");
}
