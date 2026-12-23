use std::{collections::HashMap, fmt::Display};

use crate::math::vector::Vector2;

pub struct TtfFont {
    glyphs: Vec<Glyph>,
}

#[derive(Debug, Default)]
pub struct Glyph {
    // x_min: FWord,
    // y_min: FWord,
    // x_max: FWord,
    // y_max: FWord,
    // contains all points, including implied points. alternating between on- and off-curve points
    contours: Vec<Vec<Vector2<FWord>>>,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
struct Tag {
    name: [u8; 4],
}

impl TryFrom<&str> for Tag {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let bytes: Vec<u8> = value.bytes().collect();
        let len = bytes.len();
        let name = bytes
            .try_into()
            .map_err(|_| format!("incorrect length of 'name': expected 4, got {len}").to_owned())?;
        Ok(Self { name })
    }
}

impl Display for Tag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = str::from_utf8(&self.name).unwrap_or("[invalid]");
        f.write_str(text)
    }
}

struct TableDirectory<'a> {
    dir: HashMap<Tag, (usize, usize)>,
    data: &'a [u8],
}

impl<'a> TableDirectory<'a> {
    fn get_table_data(&self, name: &str) -> Option<&'a [u8]> {
        let tag = &name.try_into().ok()?;
        let Some((offset, len)) = self.dir.get(tag) else {
            return None;
        };
        Some(&self.data[*offset..*offset + *len])
    }
}

type FWord = i16;
type UFWord = u16;

impl TtfFont {
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        let mut table_directory: HashMap<Tag, (usize, usize)> = HashMap::new();
        let mut parser = Parser::new(bytes);
        parser.skip(4);
        let num_tables = parser.read_uint16() as usize;
        parser.skip(6);
        for _ in 0..num_tables {
            let tag = parser.read_tag();
            parser.skip(4);
            let offset = parser.read_uint32() as usize;
            let len = parser.read_uint32() as usize;
            // println!("'{tag}': 0x{offset:05x}");
            table_directory.insert(tag, (offset, len));
        }
        let table_directory = TableDirectory {
            dir: table_directory,
            data: bytes,
        };
        let glyf = table_directory
            .get_table_data("glyf")
            .ok_or("missing 'glyf' table")?;
        let glyphs = parse_glyphs(glyf, 1)?;
        // println!("{:?}", &glyphs[0]);
        Ok(Self { glyphs })
    }

    pub fn get_glyph<'a>(&'a self, index: usize) -> &'a Glyph {
        &self.glyphs[index]
    }
}

fn parse_glyphs(data: &[u8], num_glyphs: usize) -> Result<Vec<Glyph>, String> {
    let mut parser = Parser::new(data);
    let mut glyphs = Vec::new();
    for _ in 0..num_glyphs {
        let num_contours = parser.read_int16();
        if num_contours < 0 {
            // TODO: compound glyph
            continue;
        }
        let num_contours = num_contours as usize;
        parser.skip(4 * 2);
        // let x_min = parser.read_fword();
        // let y_min = parser.read_fword();
        // let x_max = parser.read_fword();
        // let y_max = parser.read_fword();
        let mut contour_end_points = Vec::new();
        for _ in 0..num_contours {
            contour_end_points.push(parser.read_uint16() as usize);
        }
        let instruction_len = parser.read_uint16() as usize;
        // skip the actual instructions
        parser.skip(instruction_len);
        // repeated flags are already copied
        let mut flags = Vec::new();
        let num_points = contour_end_points.last().unwrap() + 1;
        // read flags
        let mut num_x_bytes: usize = 0;
        while flags.len() < num_points {
            let flag = parser.read_uint8();
            let num_repetitions = if bit_set(flag, 3) {
                parser.read_uint8() as usize + 1
            } else {
                1
            };
            for _ in 0..num_repetitions {
                // println!("{:2}: {flag:08b}", flags.len());
                flags.push(flag);
            }
            let x_size = if bit_set(flag, 1) {
                1
            } else {
                if bit_set(flag, 4) { 0 } else { 2 }
            };
            num_x_bytes += x_size * num_repetitions;
        }
        // read coordinates
        // the points as they appear in the file, i.e. without implied points inserted
        let mut points_compressed = Vec::new();
        let mut x_parser = parser;
        let mut y_parser = x_parser;
        y_parser.skip(num_x_bytes);
        /* glyph 0: x in [20, 580], y in [-110, 673] */
        /* Glyph { num_contours: 4, x_min: 20, y_min: -110, x_max: 580, y_max: 673, contour_end_points: [26, 38, 42, 46], points: [] } */
        let mut last_point = Vector2::zero();
        for flag in flags {
            let mut coords = [0; 2];
            let on_curve = bit_set(flag, 0);
            for j in 0..2 {
                let use8bit = bit_set(flag, 1 + j);
                let same_or_sign = bit_set(flag, 4 + j);
                let parser = if j == 0 { &mut x_parser } else { &mut y_parser };
                coords[j] = if j == 0 { last_point.x } else { last_point.y };
                if use8bit {
                    let base: FWord = parser.read_uint8().into();
                    coords[j] += base * if same_or_sign { 1 } else { -1 }
                } else if !same_or_sign {
                    coords[j] += parser.read_fword();
                }
            }
            let point = Vector2::new(coords[0], coords[1]);
            println!("{:2}: {point:?}", points_compressed.len());
            points_compressed.push((point, on_curve));
            last_point = point;
        }
        // add implied midpoints
        let mut contours = Vec::new();
        let mut start_index = 0;
        for end_index in contour_end_points {
            let mut points = Vec::new();
            for i in start_index..end_index {
                let current = points_compressed[i];
                let next_index = if i + 1 == end_index {
                    start_index
                } else {
                    i + 1
                };
                let next = points_compressed[next_index];
                points.push(current.0);
                if current.1 == next.1 {
                    points.push((current.0 + next.0) / 2);
                }
            }
            contours.push(points);
            start_index = end_index;
        }
        glyphs.push(Glyph {
            // x_min,
            // y_min,
            // x_max,
            // y_max,
            contours,
        });
        parser = y_parser;
    }
    Ok(glyphs)
}

fn bit_set(value: u8, bit: usize) -> bool {
    ((value >> bit) & 1) == 1
}

#[derive(Copy, Clone)]
struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    fn read_uint8(&mut self) -> u8 {
        let b = self.bytes[self.pos];
        // println!("read 0x{b:02x}");
        // println!("[0x{:06x}]: 0x{b:02x}", self.pos);
        self.pos += 1;
        b
    }

    fn read_int8(&mut self) -> i8 {
        self.read_uint8() as i8
    }

    fn read_uint16(&mut self) -> u16 {
        let hi = self.read_uint8() as u16;
        let lo = self.read_uint8() as u16;
        (hi << 8) | lo
    }

    fn read_int16(&mut self) -> i16 {
        self.read_uint16() as i16
    }

    fn read_uint32(&mut self) -> u32 {
        let mut result: u32 = 0;
        for _ in 0..4 {
            result = (result << 8) | (self.read_uint8() as u32);
        }
        result
    }

    fn read_int32(&mut self) -> i32 {
        self.read_uint32() as i32
    }

    fn read_tag(&mut self) -> Tag {
        let bytes = self.bytes[self.pos..self.pos + 4].try_into().unwrap();
        self.pos += 4;
        Tag {
            // name: String::from_utf8(bytes).unwrap(),
            name: bytes,
        }
    }

    fn read_short_frac(&mut self) -> u16 {
        self.read_uint16()
    }

    fn read_fixed(&mut self) -> u32 {
        self.read_uint32()
    }

    fn read_fword(&mut self) -> FWord {
        self.read_uint16() as i16
    }

    fn read_ufword(&mut self) -> UFWord {
        self.read_uint16()
    }

    fn read_fdot215(&mut self) -> u16 {
        self.read_uint16()
    }

    fn skip(&mut self, num_bytes: usize) {
        self.pos += num_bytes;
    }

    fn set_pos(&mut self, pos: usize) {
        self.pos = pos;
    }
}
