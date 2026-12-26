use std::{collections::HashMap, fmt::Display, str::FromStr};

use crate::math::vector::Vector2;

pub struct TtfFont {
    // the order of glyphs here is the same as the order in the ttf file
    glyphs: Vec<Glyph>,
    char_mappings: HashMap<char, usize>,
    pub units_per_em: u16,
}

pub struct Glyph {
    pub data: GlyphData,
}

#[derive(Debug)]
pub enum GlyphData {
    // contains all points, including implied points. alternating between on- and off-curve points
    Simple {
        contours: Vec<Vec<Vector2<FWord>>>,
        // to be taken component-wise
        min: Vector2<FWord>,
        max: Vector2<FWord>,
    },
    Compound,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
struct Tag {
    name: [u8; 4],
}

impl FromStr for Tag {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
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
    fn get_data(&self, name: &str) -> Result<&'a [u8], String> {
        self.get_location_size(name)
            .map(|(offset, len)| &self.data[offset..offset + len])
    }

    fn get_location_size(&self, name: &str) -> Result<(usize, usize), String> {
        let tag = Tag::from_str(name)?;
        self.dir
            .get(&tag)
            .copied()
            .ok_or(format!("missing '{name}' table"))
    }

    fn get_location(&self, name: &str) -> Result<usize, String> {
        self.get_location_size(name).map(|(loc, _)| loc)
    }
}

#[derive(Copy, Clone, Default)]
struct CmapSubtable {
    platform_id: u16,
    platform_specific_id: u16,
    offset: usize,
    format: u16,
    len: usize,
}

impl Display for CmapSubtable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{:2}/{:2} @ 0x{:05x}: format = {:2}, len = 0x{:05x}",
            self.platform_id, self.platform_specific_id, self.offset, self.format, self.len,
        )
    }
}

struct Cmap4Segment {
    start_code: u16,
    end_code: u16,
    id_delta: u16,
    id_range_offset: usize,
}

impl Display for Cmap4Segment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            // "'cmap' type 4 segment: '{}' - '{}' (0x{:04x} - 0x{:04x}): delta = 0x{:04x}, range_offset = 0x{:04x}",
            "'{}' - '{}' (0x{:04x} - 0x{:04x}): delta = 0x{:04x}, range_offset = 0x{:04x}",
            u32_to_char(self.start_code as u32).unwrap_or('\u{FFFD}'),
            u32_to_char(self.end_code as u32).unwrap_or('\u{FFFD}'),
            self.start_code,
            self.end_code,
            self.id_delta,
            self.id_range_offset,
        )
    }
}

type FWord = i16;
type UFWord = u16;

impl TtfFont {
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        let mut table_directory: HashMap<Tag, (usize, usize)> = HashMap::new();
        let mut parser = Parser::new(bytes);
        parser.skip(4);
        // read table locations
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
        // info from 'head' table (units per em, num bytes per loc lookup)
        parser.set_pos(table_directory.get_location("head")?);
        parser.skip(18);
        let units_per_em = parser.read_uint16();
        println!("{units_per_em} units / em");
        parser.skip(30);
        let num_bytes_per_loc_lookup = if parser.read_int16() == 0 { 2 } else { 4 };
        // info from 'maxp' table (num glyphs)
        parser.set_pos(table_directory.get_location("maxp")?);
        parser.skip(4);
        let num_glyphs = parser.read_uint16() as usize;
        println!("{num_glyphs} glyphs");
        // info from 'loca' table (glyph locations)
        parser.set_pos(table_directory.get_location("loca")?);
        let glyph_locations = get_glyph_locations(parser, num_glyphs, num_bytes_per_loc_lookup);
        // info from 'cmap' table (character to glyph mappings)
        let char_mappings = get_char_mappings(table_directory.get_data("cmap")?)?;
        // info from 'glyf' table (glyph data)
        let glyf = table_directory.get_data("glyf")?;
        let glyphs = parse_glyphs(glyf, &glyph_locations)?;
        Ok(Self {
            glyphs,
            char_mappings,
            units_per_em,
        })
    }

    pub fn get_glyph(&self, character: char) -> &Glyph {
        &self.glyphs[self.char_mappings.get(&character).copied().unwrap_or(0)]
    }
}

fn get_glyph_locations(
    mut parser: Parser,
    num_glyphs: usize,
    num_bytes_per_loc_lookup: i32,
) -> Vec<usize> {
    let mut glyph_locations = Vec::new();
    for _ in 0..num_glyphs {
        glyph_locations.push(if num_bytes_per_loc_lookup == 2 {
            (parser.read_uint16() as usize) * 2
        } else {
            parser.read_uint32() as usize
        });
    }
    glyph_locations
}

fn get_char_mappings(data: &[u8]) -> Result<HashMap<char, usize>, String> {
    let mut parser = Parser::new(data);
    parser.skip(2);
    let num_subtables = parser.read_uint16() as usize;
    println!("{num_subtables} 'cmap' subtables:");
    let mut subtables = Vec::new();
    // figure out platform_[specific_]id and location of each subtable
    for _ in 0..num_subtables {
        let platform_id = parser.read_uint16();
        let platform_specific_id = parser.read_uint16();
        let offset = parser.read_uint32() as usize;
        let subtable = CmapSubtable {
            platform_id,
            platform_specific_id,
            offset,
            ..Default::default()
        };
        // default score is -1
        subtables.push((subtable, -1));
    }
    // figure out best subtable based on their format (and being non-empty). a
    // higher score means a better subtable. out of all available subtables
    // with non-zero length, we first search for a 0/4, then 3/10, then 0/3 and
    // then 3/1 platforms. if none are found, we give an error.
    let preferred_platform_order = [(3, 1), (0, 3), (3, 10), (0, 4)];
    for (subtable, score) in &mut subtables {
        parser.set_pos(subtable.offset);
        subtable.format = parser.read_uint16();
        // this is a bit overkill because currently only formats 4 and 12 area
        // supported
        subtable.len = match subtable.format {
            0 | 2 | 4 | 6 => parser.read_uint16() as usize,
            8 | 10 | 12 | 13 => {
                parser.skip(2);
                parser.read_uint32() as usize
            }
            14 => parser.read_uint32() as usize,
            f => return Err(format!("invalid subtable format: {f}")),
        };
        println!("  {subtable}");
        // invalid subtables keep a score of -1. valid subtables get assigned a
        // non-negative score based on their platform ids.
        if subtable.len > 0 && (subtable.format == 4 || subtable.format == 12) {
            *score = preferred_platform_order
                .iter()
                .position(|&inner| (subtable.platform_id, subtable.platform_specific_id) == inner)
                .unwrap_or_default() as i32
        }
    }
    subtables.sort_by_key(|(_, score)| *score);
    let best_subtable = subtables
        .iter()
        .filter(|(_, score)| *score >= 0)
        .last()
        .copied()
        .ok_or("unable to find suitable 'cmap' subtable".to_owned())?
        .0;
    println!(
        "best subtable is {:2}/{:2}",
        best_subtable.platform_id, best_subtable.platform_specific_id
    );
    let start = best_subtable.offset;
    let end = best_subtable.offset + best_subtable.len;
    let subtable_data = &data[start..end];
    match best_subtable.format {
        4 => parse_cmap_table_4(subtable_data),
        12 => parse_cmap_table_12(subtable_data),
        f => Err(format!("invalid subtable format: {f}")),
    }
}

fn parse_cmap_table_4(data: &[u8]) -> Result<HashMap<char, usize>, String> {
    let mut parser = Parser::new(data);
    parser.skip(6);
    let num_segments = parser.read_uint16() as usize / 2;
    println!("'cmap' table type 4: {num_segments} segments");
    let array_size = num_segments * 2;
    let mut end_parser = parser;
    end_parser.skip(6);
    let mut start_parser = end_parser;
    start_parser.skip(array_size + 2);
    let mut delta_parser = start_parser;
    delta_parser.skip(array_size);
    let mut range_offset_parser = delta_parser;
    range_offset_parser.skip(array_size);
    let range_offset_addr = range_offset_parser.pos;
    let mut segments = Vec::new();
    for _ in 0..num_segments {
        let start_code = start_parser.read_uint16();
        let end_code = end_parser.read_uint16();
        let id_delta = delta_parser.read_uint16();
        let id_range_offset = range_offset_parser.read_uint16() as usize;
        segments.push(Cmap4Segment {
            start_code,
            end_code,
            id_delta,
            id_range_offset,
        });
    }
    let mut mappings = HashMap::new();
    for (seg_index, segment) in segments.iter().enumerate() {
        // println!("  {seg_index:4}/{num_segments:4}: {segment}");
        let offset = segment.id_range_offset;
        for code in segment.start_code..=segment.end_code {
            let unicode = u32_to_char(code as u32)?;
            if offset == 0 {
                mappings.insert(unicode, segment.id_delta.wrapping_add(code) as usize);
            } else {
                let c_minus_start_code = code as usize - segment.start_code as usize;
                let glyph_index_addr =
                    // idRangeOffset[i]
                    offset
                    // + 2 * (c - startCode[i])
                    + 2 * c_minus_start_code
                    // + (Ptr) &idRangeOffset[i]
                    + range_offset_addr + 2 * seg_index;
                parser.set_pos(glyph_index_addr);
                let almost_glyph_id = parser.read_uint16();
                if almost_glyph_id != 0 {
                    mappings.insert(
                        unicode,
                        segment.id_delta.wrapping_add(almost_glyph_id) as usize,
                    );
                }
            }
        }
    }
    Ok(mappings)
}

fn parse_cmap_table_12(data: &[u8]) -> Result<HashMap<char, usize>, String> {
    let mut parser = Parser::new(data);
    parser.skip(12);
    let num_groups = parser.read_uint32() as usize;
    println!("'cmap' table type 12: {num_groups} groups");
    let mut mappings = HashMap::new();
    for i in 0..num_groups {
        let start_code = parser.read_uint32();
        let end_code = parser.read_uint32();
        let start_glyph = parser.read_uint32() as usize;
        // println!(
        //     "  {i:4}/{num_groups:4}: '{}' - '{}' (0x{:04x} - 0x{:04x}): start_glyph = {}",
        //     u32_to_char(start_code).unwrap_or('\u{FFFD}'),
        //     u32_to_char(end_code).unwrap_or('\u{FFFD}'),
        //     start_code,
        //     end_code,
        //     start_glyph
        // );
        for code in start_code..=end_code {
            mappings.insert(
                u32_to_char(code)?,
                (code - start_code) as usize + start_glyph,
            );
        }
    }
    Ok(mappings)
}

fn u32_to_char(code: u32) -> Result<char, String> {
    char::from_u32(code).ok_or_else(|| format!("invalid character code: 0x{code:04x}"))
}

fn parse_glyphs(data: &[u8], glyph_locations: &[usize]) -> Result<Vec<Glyph>, String> {
    let parser = Parser::new(data);
    let mut glyphs = Vec::new();
    // glyphs.push(parse_glyph(parser, glyph_locations[0], None, 0)?);
    for (index, location) in glyph_locations.iter().enumerate() {
        let glyph = match parse_glyph(parser, *location, index) {
            Ok(g) => g,
            Err(msg) => {
                println!("{msg}");
                continue;
            }
        };
        glyphs.push(glyph);
    }
    Ok(glyphs)
}

fn parse_glyph(mut parser: Parser, location: usize, index: usize) -> Result<Glyph, String> {
    parser.set_pos(location);
    if !parser.is_valid_pos() {
        return Err(format!(
            "skipping glyph {index:4}: offset out of bounds (0x{:05x})",
            parser.pos,
        ));
    }
    let num_contours = parser.read_int16();
    if num_contours == 0 {
        return Err(format!("skipping glyph {index:4}: zero contours",));
    }
    let glyph_data = if num_contours >= 0 {
        parse_simple_glyph(parser, num_contours as usize, index)
    } else {
        parse_compound_glyph(parser)
    };
    let glyph = Glyph { data: glyph_data };
    Ok(glyph)
}

fn parse_simple_glyph(mut parser: Parser, num_contours: usize, index: usize) -> GlyphData {
    let x_min = parser.read_fword();
    let y_min = parser.read_fword();
    let x_max = parser.read_fword();
    let y_max = parser.read_fword();
    // println!("    {x_min} <= x <= {x_max}, {y_min} <= y <= {y_max}");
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
    // read flags, determine number of bytes that x coordinates take up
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
    let mut y_parser = parser;
    y_parser.skip(num_x_bytes);
    let mut min = Vector2::new(FWord::MAX, FWord::MAX);
    let mut max = Vector2::new(FWord::MIN, FWord::MIN);
    let mut last_point = Vector2::zero();
    for flag in flags {
        let mut coords = [0; 2];
        let on_curve = bit_set(flag, 0);
        for (j, coord) in coords.iter_mut().enumerate() {
            let use8bit = bit_set(flag, 1 + j);
            let same_or_sign = bit_set(flag, 4 + j);
            let parser = if j == 0 { &mut x_parser } else { &mut y_parser };
            *coord = if j == 0 { last_point.x } else { last_point.y };
            if use8bit {
                let base: FWord = parser.read_uint8().into();
                *coord += base * if same_or_sign { 1 } else { -1 }
            } else if !same_or_sign {
                *coord += parser.read_fword();
            }
        }
        let point = Vector2::new(coords[0], coords[1]);
        // println!("{:2}: {point:?}", points_compressed.len());
        min = min.min(point);
        max = max.max(point);
        points_compressed.push((point, on_curve));
        last_point = point;
    }
    // check bounds
    let bounds = [
        (x_min, min.x, false, false),
        (y_min, min.y, true, false),
        (x_max, max.x, false, true),
        (y_max, max.y, true, true),
    ];
    for (expected, actual, is_y, is_max) in bounds {
        let ord = expected.cmp(&actual);
        if ord.is_eq() {
            continue;
        }
        println!(
            "glyph {index:4}: {0} violation of glyph bounds. specified {1} {2}: {3}, actual {1} {2}: {4}",
            if is_max ^ ord.is_lt() {
                "weak"
            } else {
                "strong"
            },
            if is_y { "y" } else { "x" },
            if is_max { "max" } else { "min" },
            expected,
            actual
        )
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
    GlyphData::Simple { contours, min, max }
}

fn parse_compound_glyph(parser: Parser) -> GlyphData {
    GlyphData::Compound
}

fn bit_set(value: u8, bit: usize) -> bool {
    ((value >> bit) & 1) == 1
}

// fn format_glyph(unicode: Option<char>, index: usize) -> String {
//     format!("glyph '{}' (index {index:4})", unicode.unwrap_or(' '))
// }

#[derive(Copy, Clone)]
struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    fn is_valid_pos(&self) -> bool {
        self.pos < self.bytes.len()
    }

    fn skip(&mut self, num_bytes: usize) {
        self.pos += num_bytes;
    }

    fn set_pos(&mut self, pos: usize) {
        self.pos = pos;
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
        Tag { name: bytes }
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
}
