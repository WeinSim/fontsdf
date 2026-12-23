use std::{collections::HashMap, fmt::Display};

use crate::math::vector::Vector2;

pub struct TtfFont {
    glyphs: Vec<Glyph>,
}

#[derive(Debug, Default)]
pub struct Glyph {
    pub num_contours: usize,
    x_min: FWord,
    y_min: FWord,
    x_max: FWord,
    y_max: FWord,
    contour_end_points: Vec<usize>,
    // all points, including implied points. alternating between on- and off-curve points
    points: Vec<Vector2<FWord>>,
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

impl Display for Tag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = str::from_utf8(&self.name).unwrap();
        f.write_str(text)
    }
}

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
        println!("{:?}", &glyphs[0]);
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
        let x_min = parser.read_fword();
        let y_min = parser.read_fword();
        let x_max = parser.read_fword();
        let y_max = parser.read_fword();
        let mut contour_end_points = Vec::new();
        for _ in 0..num_contours {
            contour_end_points.push(parser.read_uint16() as usize);
        }
        let instruction_len = parser.read_uint16() as usize;
        // skip the actual instructions
        parser.skip(instruction_len);
        // repeated flags are already copied
        let mut flags = Vec::new();
        // the points as they appear in the file, i.e. without implied points inserted
        let mut points_compressed = Vec::new();
        if let Some(&num_points) = contour_end_points.last() {
            while flags.len() < num_points {
                let flag = parser.read_uint8();
                let num_repetitions = if bit_set(flag, 3) {
                    parser.read_uint8() as usize
                } else {
                    1
                };
                for _ in 0..num_repetitions {
                    flags.push(flag);
                }
            }
            let x_parser = parser;
            let y_parser = x_parser;
            let mut last_point = Vector2::zero();
            for flag in flags {
                let mut coords = [0; 2];
                let on_curve = bit_set(flag, 0);
                for j in 0..2 {
                    let use16bit = bit_set(flag, 1 + j);
                    let same = bit_set(flag, 4 + j);
                    let mut parser = if j == 0 { x_parser } else { y_parser };
                    coords[j] = if use16bit {
                        let base: FWord = parser.read_uint8().into();
                        base * (if same { 1 } else { -1 })
                    } else {
                        let last = if j == 0 { last_point.x } else { last_point.y };
                        if same {
                            last
                        } else {
                            last + parser.read_uint16() as FWord
                        }
                    };
                }
                let point = Vector2::new(coords[0], coords[1]);
                points_compressed.push((point, on_curve));
                last_point = point;
            }
        }
        glyphs.push(Glyph {
            num_contours,
            x_min,
            y_min,
            x_max,
            y_max,
            contour_end_points,
            points: Vec::new(),
        });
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
