use std::collections::HashSet;
use std::iter::FromIterator;
use std::ops::BitOr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Day(u8);

impl Day {
    pub fn new(day: u8) -> Option<Self> {
        match day {
            1..=31 => Some(Self(day)),
            _ => None,
        }
    }

    pub fn all() -> impl Iterator<Item = Self> {
        (1..=31).map(Self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Weekday {
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    Sun,
}

impl Weekday {
    pub fn all() -> impl Iterator<Item = Self> {
        [
            Self::Mon,
            Self::Tue,
            Self::Wed,
            Self::Thu,
            Self::Fri,
            Self::Sat,
            Self::Sun,
        ]
        .into_iter()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Month {
    Jan,
    Feb,
    Mar,
    Apr,
    May,
    Jun,
    Jul,
    Aug,
    Sep,
    Oct,
    Nov,
    Dec,
}

impl Month {
    pub fn all() -> impl Iterator<Item = Self> {
        [
            Self::Jan,
            Self::Feb,
            Self::Mar,
            Self::Apr,
            Self::May,
            Self::Jun,
            Self::Jul,
            Self::Aug,
            Self::Sep,
            Self::Oct,
            Self::Nov,
            Self::Dec,
        ]
        .into_iter()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum CellType {
    Filled,
    Weekday(Weekday),
    Day(Day),
    Month(Month),
    Shape(Shape),
}

#[derive(Debug, Clone, Copy)]
pub struct Board {
    bitmap: u64,
    cells: [[CellType; 7]; 8],
}

impl Default for Board {
    fn default() -> Self {
        let mut cells = std::array::repeat(std::array::repeat(CellType::Filled));

        Day::all()
            .zip(Day::all().map(Self::day_pos))
            .for_each(|(d, (row, col))| cells[row][col] = CellType::Day(d));

        Weekday::all()
            .zip(Weekday::all().map(Self::weekday_pos))
            .for_each(|(wd, (row, col))| cells[row][col] = CellType::Weekday(wd));

        Month::all()
            .zip(Month::all().map(Self::month_pos))
            .for_each(|(m, (row, col))| cells[row][col] = CellType::Month(m));

        let mut bitmap = 0;
        for y in 0..8 {
            for x in 0..7 {
                if cells[y][x] == CellType::Filled {
                    bitmap |= 1 << (y * 8 + x);
                }
            }
            bitmap |= 1 << (y * 8 + 7);
        }

        Self { bitmap, cells }
    }
}

impl Board {
    pub fn new(weekday: Weekday, day: Day, month: Month) -> Self {
        let mut board = Self::default();
        board.set_date(weekday, day, month);

        board
    }

    pub fn bitmap(&self) -> u64 {
        self.bitmap
    }

    fn set(&mut self, row: usize, col: usize, cell: CellType) {
        self.bitmap |= 1 << (row * 8 + col);
        self.cells[row][col] = cell;
    }

    fn set_date(&mut self, weekday: Weekday, day: Day, month: Month) {
        let (row, col) = Self::weekday_pos(weekday);
        self.set(row, col, CellType::Weekday(weekday));

        let (row, col) = Self::day_pos(day);
        self.set(row, col, CellType::Day(day));

        let (row, col) = Self::month_pos(month);
        self.set(row, col, CellType::Month(month));
    }

    fn weekday_pos(weekday: Weekday) -> (usize, usize) {
        match weekday {
            Weekday::Sun => (6, 3),
            Weekday::Mon => (6, 4),
            Weekday::Tue => (6, 5),
            Weekday::Wed => (6, 6),
            Weekday::Thu => (7, 4),
            Weekday::Fri => (7, 5),
            Weekday::Sat => (7, 6),
        }
    }

    fn day_pos(day: Day) -> (usize, usize) {
        let day_index = (day.0 - 1) as usize;
        (2 + (day_index / 7), day_index % 7)
    }

    fn month_pos(month: Month) -> (usize, usize) {
        let month_index = month as u8 as usize;
        (month_index / 6, month_index % 6)
    }

    pub fn get_mask_bits(row: usize, col: usize, mask: Mask) -> Option<u64> {
        ((row + mask.h) <= 8 && (col + mask.w) <= 7).then(|| {
            mask.mask[0..mask.h]
                .iter()
                .enumerate()
                .map(|(y, r)| {
                    r[0..mask.w]
                        .iter()
                        .enumerate()
                        .flat_map(|(x, v)| v.then_some(x))
                        // .inspect(|x| { println!("x = {x}, y = {y}, row = {row}, col = {col}"); })
                        // .inspect(|_| { dbg!(mask, col + mask.w); })
                        .map(|x| x + col + (y + row) * 8)
                        .map(|i| 1 << i)
                        .fold(0, u64::bitor)
                })
                .fold(0, u64::bitor)
        })
    }

    pub fn add_shape(&self, row: usize, col: usize, shape: Shape, mask: Mask) -> Option<Self> {
        let mask_bits = Self::get_mask_bits(row, col, mask)?;
        if mask_bits & self.bitmap > 0 {
            return None;
        }

        let mut cells = self.cells;

        (0..64)
            .filter_map(|i| ((mask_bits & (1 << i)) > 0).then_some((i / 8, i % 8)))
            .for_each(|(row, col)| cells[row][col] = CellType::Shape(shape));

        // mask_bits
        //     .to_le_bytes()
        //     .into_iter()
        //     .rev()
        //     .enumerate()
        //     .filter(|(_, row)| *row > 0)
        //     .for_each(|(y, row)| {
        //         (0..8)
        //             .filter(|x| (row & (1 << x)) > 0)
        //             .for_each(|x| cells[y][x] = CellType::Shape(shape))
        //     });

        Some(Self {
            bitmap: self.bitmap | mask_bits,
            cells,
        })
    }

    pub fn is_done(&self) -> bool {
        self.bitmap == u64::MAX
    }
}

impl std::fmt::Display for Board {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut borders = <[[(bool, bool, bool, bool); 7]; 8]>::default();
        for y in 0..8 {
            for x in 0..7 {
                let t @ CellType::Shape(_) = self.cells[y][x] else {
                    continue;
                };

                borders[y][x] = (
                    x == 0 || self.cells[y][x - 1] != t,
                    y == 0 || self.cells[y - 1][x] != t,
                    x == 6 || self.cells[y][x + 1] != t,
                    y == 7 || self.cells[y + 1][x] != t,
                );
            }
        }

        writeln!(f, "+-----------------------------------+")?;
        for (y, row) in self.cells.iter().enumerate() {
            let mut lines = <[[[char; 5]; 7]; 5]>::default();
            for (x, cell) in row.iter().enumerate() {
                let ls: [[char; 5]; 5] = match cell {
                    CellType::Filled => std::array::repeat(std::array::repeat(' ')),
                    CellType::Weekday(wd) => [
                        std::array::repeat(' '),
                        std::array::repeat(' '),
                        match wd {
                            Weekday::Mon => [' ', 'M', 'O', 'N', ' '],
                            Weekday::Tue => [' ', 'T', 'U', 'E', ' '],
                            Weekday::Wed => [' ', 'W', 'E', 'D', ' '],
                            Weekday::Thu => [' ', 'T', 'H', 'U', ' '],
                            Weekday::Fri => [' ', 'F', 'R', 'I', ' '],
                            Weekday::Sat => [' ', 'S', 'A', 'T', ' '],
                            Weekday::Sun => [' ', 'S', 'U', 'N', ' '],
                        },
                        std::array::repeat(' '),
                        std::array::repeat(' '),
                    ],
                    CellType::Day(Day(d)) => [
                        std::array::repeat(' '),
                        std::array::repeat(' '),
                        match d {
                            1..=9 => [' ', ' ', char::from_digit(*d as u32, 10).unwrap(), ' ', ' '],
                            _ => [
                                ' ',
                                char::from_digit((*d / 10) as u32, 10).unwrap(),
                                char::from_digit((*d % 10) as u32, 10).unwrap(),
                                ' ',
                                ' ',
                            ],
                        },
                        std::array::repeat(' '),
                        std::array::repeat(' '),
                    ],
                    CellType::Month(m) => [
                        std::array::repeat(' '),
                        std::array::repeat(' '),
                        match m {
                            Month::Jan => [' ', 'J', 'A', 'N', ' '],
                            Month::Feb => [' ', 'F', 'E', 'B', ' '],
                            Month::Mar => [' ', 'M', 'A', 'R', ' '],
                            Month::Apr => [' ', 'A', 'P', 'R', ' '],
                            Month::May => [' ', 'M', 'A', 'Y', ' '],
                            Month::Jun => [' ', 'J', 'U', 'N', ' '],
                            Month::Jul => [' ', 'J', 'U', 'L', ' '],
                            Month::Aug => [' ', 'A', 'U', 'G', ' '],
                            Month::Sep => [' ', 'S', 'E', 'P', ' '],
                            Month::Oct => [' ', 'O', 'C', 'T', ' '],
                            Month::Nov => [' ', 'N', 'O', 'V', ' '],
                            Month::Dec => [' ', 'D', 'E', 'C', ' '],
                        },
                        std::array::repeat(' '),
                        std::array::repeat(' '),
                    ],
                    CellType::Shape(shape) => std::array::repeat(std::array::repeat(match shape {
                        Shape::FPentomino => ':',
                        Shape::ITetromino => '=',
                        Shape::LPentomino => '7',
                        Shape::LTetromino => 'n',
                        Shape::PPentomino => 'Z',
                        Shape::SPentomino => '9',
                        Shape::STetromino => 'H',
                        Shape::TPentomino => '#',
                        Shape::UPentomino => '&',
                        Shape::VPentomino => '@',
                    })),
                    // CellType::Shape(_) => {
                    //     let (left, top, right, bottom) = borders[y][x];
                    //     let left_char = if left { '|' } else { ' ' };
                    //     let top_char = if top { '—' } else { ' ' };
                    //     let right_char = if right { '|' } else { ' ' };
                    //     let bottom_char = if bottom { '—' } else { ' ' };
                    //
                    //     [
                    //         [
                    //             if left { '+' } else { top_char },
                    //             top_char,
                    //             top_char,
                    //             top_char,
                    //             if right { '+' } else { top_char },
                    //         ],
                    //         [left_char, ' ', ' ', ' ', right_char],
                    //         [left_char, ' ', ' ', ' ', right_char],
                    //         [left_char, ' ', ' ', ' ', right_char],
                    //         [
                    //             if left { '+' } else { bottom_char },
                    //             bottom_char,
                    //             bottom_char,
                    //             bottom_char,
                    //             if right { '+' } else { bottom_char },
                    //         ],
                    //     ]
                    // }
                };

                ls.into_iter()
                    .enumerate()
                    .for_each(|(y, line)| lines[y][x] = line);
            }

            for line in lines {
                writeln!(f, "|{}|", line.into_iter().flatten().collect::<Box<str>>())?;
            }
        }
        writeln!(f, "+-----------------------------------+")
    }
}

type MaskBits = [[bool; 4]; 4];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Mask {
    h: usize,
    w: usize,
    mask: MaskBits,
}

impl Mask {
    pub fn new<const W: usize, const H: usize>(shape: [[bool; W]; H]) -> Self {
        let mut mask = MaskBits::default();

        for r in 0..H {
            for c in 0..W {
                mask[r][c] = shape[r][c];
            }
        }

        Self { h: H, w: W, mask }
    }

    fn mirror_vertical(&self) -> Self {
        let mut mask = MaskBits::default();

        for (dest, source) in (0..self.w).rev().enumerate() {
            for row in 0..self.h {
                mask[row][dest] = self.mask[row][source];
            }
        }

        Self {
            h: self.h,
            w: self.w,
            mask,
        }
    }

    fn mirror_horizontal(&self) -> Self {
        let mut mask = MaskBits::default();

        for col in 0..self.w {
            for (dest, source) in (0..self.h).rev().enumerate() {
                mask[dest][col] = self.mask[source][col];
            }
        }

        Self {
            h: self.h,
            w: self.w,
            mask,
        }
    }

    fn rotate(&self) -> Self {
        let mut mask = MaskBits::default();

        for (dest, source) in (0..self.h).rev().enumerate() {
            for col in 0..self.w {
                mask[col][dest] = self.mask[source][col];
            }
        }

        Self {
            h: self.w,
            w: self.h,
            mask,
        }
    }

    pub fn dim(&self) -> (usize, usize) {
        (self.w, self.h)
    }

    pub fn get_permutations(self) -> impl Iterator<Item = Mask> {
        let mirrored = self.mirror_vertical();
        let masks: HashSet<Mask> = HashSet::from_iter(
            std::iter::successors(Some(self), |mask| Some(mask.rotate()))
                .take(4)
                .chain(std::iter::successors(Some(mirrored), |mask| Some(mask.rotate())).take(4)),
        );

        masks.into_iter()
    }
}

impl std::fmt::Display for Mask {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (x, o) = if f.alternate() {
            ('#', ' ')
        } else {
            ('1', '0')
        };

        for row in 0..self.h {
            if row > 0 {
                write!(f, "\n")?;
            }

            for col in 0..self.w {
                write!(f, "{}", if self.mask[row][col] { x } else { o })?;
            }
        }

        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u16)]
pub enum Shape {
    ///  #
    /// ##
    /// #
    /// #
    FPentomino,

    /// #
    /// #
    /// #
    /// #
    ITetromino,

    /// #
    /// #
    /// #
    /// ##
    LPentomino,

    /// #
    /// #
    /// ##
    ///
    LTetromino,

    /// ##
    /// ##
    /// #
    ///
    PPentomino,

    ///  ##
    ///  #
    /// ##
    ///
    SPentomino,

    ///
    ///  ##
    /// ##
    ///
    STetromino,

    /// ###
    ///  #
    ///  #
    ///
    TPentomino,

    ///
    /// # #
    /// ###
    ///
    UPentomino,

    /// #
    /// #
    /// ###
    ///
    VPentomino,
}

impl Shape {
    fn get_mask(&self) -> Mask {
        match self {
            Self::FPentomino => {
                Mask::new([[false, true], [true, true], [true, false], [true, false]])
            }
            Self::ITetromino => Mask::new([[true], [true], [true], [true]]),
            Self::LPentomino => {
                Mask::new([[true, false], [true, false], [true, false], [true, true]])
            }
            Self::LTetromino => Mask::new([[true, false], [true, false], [true, true]]),
            Self::PPentomino => Mask::new([[true, true], [true, true], [true, false]]),
            Self::SPentomino => Mask::new([
                [false, true, true],
                [false, true, false],
                [true, true, false],
            ]),
            Self::STetromino => Mask::new([[false, true, true], [true, true, false]]),
            Self::TPentomino => Mask::new([
                [true, true, true],
                [false, true, false],
                [false, true, false],
            ]),
            Self::UPentomino => Mask::new([[true, false, true], [true, true, true]]),
            Self::VPentomino => Mask::new([
                [true, false, false],
                [true, false, false],
                [true, true, true],
            ]),
        }
    }

    pub fn get_masks(&self) -> impl Iterator<Item = Mask> {
        let m = self.get_mask();
        m.get_permutations()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::iter::FromIterator;

    use super::Mask;

    fn get_rotation_count(mask: Mask) -> usize {
        let masks = mask.get_permutations();

        masks.iter().inspect(|mask| println!("{mask:#}\n")).count()
    }

    macro_rules! m {
        ($($tt:tt),*$(,)?) => {
            Mask::new([$($tt),*])
        };
    }

    #[test]
    fn test_mask_rotation() {
        assert_eq!(m![[true]].rotate(), m![[true]]);

        assert_eq!(m![[true, true]].rotate(), m![[true], [true]]);

        assert_eq!(
            m![[true, true], [true, false]].rotate(),
            m![[true, true], [false, true]]
        );

        let complex = m![
            [true, false, false, false],
            [true, true, false, false],
            [false, true, true, true],
            [true, true, false, true],
        ];
        println!("{complex:#}\n");
        assert_eq!(
            complex.rotate(),
            m![
                [true, false, true, true],
                [true, true, true, false],
                [false, true, false, false],
                [true, true, false, false],
            ]
        );
    }

    #[test]
    fn test_mask_rotation_count() {
        let one = m![[true]];
        assert_eq!(get_rotation_count(one), 1);

        let two = m![[true, true]];
        assert_eq!(get_rotation_count(two), 2);

        let four = m![[true, true], [true, false],];
        assert_eq!(get_rotation_count(four), 4);

        let eight = m![
            [true, true, false],
            [false, true, true],
            [false, true, true],
        ];
        assert_eq!(get_rotation_count(eight), 8);
    }
}
