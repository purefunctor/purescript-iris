use std::cell::RefCell;
use std::hash::BuildHasher;
use std::sync::{Arc, OnceLock};

use functional::tree::Origin;
use line_index::{LineCol, LineIndex, WideEncoding};
use rustc_hash::{FxBuildHasher, FxHashMap};
use smallvec::SmallVec;
use smol_str::SmolStr;
use stabilizing::StabilizedModule;
use syntax::{SyntaxNode, TextSize};

use crate::module::{INDEX_FILENAME, Module};
use crate::program_text::NameIndex;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub line: u32,
    pub column: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OriginMapping {
    pub(crate) generated: Position,
    pub(crate) origin: Option<Origin>,
    pub(crate) name: Option<NameIndex>,
}

#[derive(Debug, Default, Eq)]
pub(crate) struct OriginMappings {
    pub(crate) mappings: Box<[OriginMapping]>,
    pub(crate) names: Box<[SmolStr]>,
}

impl OriginMappings {
    fn iter(&self) -> impl ExactSizeIterator<Item = (Position, Option<Origin>, Option<&SmolStr>)> {
        self.mappings.iter().map(|mapping| {
            (mapping.generated, mapping.origin, mapping.name.map(|id| id.resolve(&self.names)))
        })
    }
}

impl PartialEq for OriginMappings {
    fn eq(&self, other: &OriginMappings) -> bool {
        self.iter().eq(other.iter())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceMapping {
    pub generated: Position,
    pub source: Option<Position>,
    pub name: Option<SmolStr>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceMap {
    mappings: Arc<CompactMappings>,
}

#[derive(Debug)]
struct CompactMappings {
    origins: Arc<OriginMappings>,
    positions: Vec<ResolvedPosition>,
    decoded: OnceLock<Vec<SourceMapping>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ResolvedPosition(u64);

impl ResolvedPosition {
    const UNMAPPED: ResolvedPosition = ResolvedPosition(0);

    fn new(line: u32, column: u32) -> ResolvedPosition {
        ResolvedPosition((u64::from(line + 1) << 32) | u64::from(column))
    }

    fn position(self) -> Option<Position> {
        let line = ((self.0 >> 32) as u32).checked_sub(1)?;
        Some(Position { line, column: self.0 as u32 })
    }
}

impl CompactMappings {
    fn entries(&self) -> impl Iterator<Item = (Position, Option<Position>, Option<&SmolStr>)> {
        let mut previous = None;
        self.origins.mappings.iter().zip(&self.positions).filter_map(move |(mapping, &position)| {
            let source = position.position();
            let name = source.and(mapping.name);
            if let Some((line, previous_position, previous_name)) = previous
                && line == mapping.generated.line
                && previous_position == position
                && NameIndex::equal(previous_name, name, &self.origins.names)
            {
                return None;
            }
            previous = Some((mapping.generated.line, position, name));
            let name = name.map(|id| id.resolve(&self.origins.names));
            Some((mapping.generated, source, name))
        })
    }
}

impl PartialEq for CompactMappings {
    fn eq(&self, other: &Self) -> bool {
        self.entries().eq(other.entries())
    }
}

impl Eq for CompactMappings {}

impl SourceMap {
    pub fn mappings(&self) -> &[SourceMapping] {
        self.mappings.decoded.get_or_init(|| {
            let mappings = self.mappings.entries().map(|(generated, source, name)| SourceMapping {
                generated,
                source,
                name: name.cloned(),
            });
            let mut decoded = Vec::with_capacity(self.mappings.positions.len());
            decoded.extend(mappings);
            decoded
        })
    }

    pub fn to_json(&self, source: &str, content: Option<&str>) -> String {
        let mut segments = Vec::with_capacity(self.mappings.positions.len() * 6);
        let mut names = SmallVec::<[&SmolStr; 4]>::new();
        let mut ids = FxHashMap::default();
        let mut previous_generated = Position { line: 0, column: 0 };
        let mut previous_source = Position { line: 0, column: 0 };
        let mut previous_name = 0;
        for (generated, source, name) in self.mappings.entries() {
            if generated.line != previous_generated.line {
                let lines = (generated.line - previous_generated.line) as usize;
                segments.resize(segments.len() + lines, b';');
                previous_generated.column = 0;
            } else if !segments.is_empty() {
                segments.push(b',');
            }
            let column = u64::from(generated.column - previous_generated.column) * 2;
            previous_generated = generated;
            if let Some(source) = source {
                let source_line = delta(source.line, previous_source.line);
                let source_column = delta(source.column, previous_source.column);
                if column | source_line | source_column < 32 {
                    segments.extend_from_slice(&[
                        DIGITS[column as usize],
                        b'A',
                        DIGITS[source_line as usize],
                        DIGITS[source_column as usize],
                    ]);
                } else {
                    push_vlq(&mut segments, column);
                    segments.push(b'A');
                    push_vlq(&mut segments, source_line);
                    push_vlq(&mut segments, source_column);
                }
                previous_source = source;
                if let Some(name) = name {
                    let id = *ids.entry(name).or_insert_with(|| {
                        names.push(name);
                        names.len() as u32 - 1
                    });
                    push_vlq(&mut segments, delta(id, previous_name));
                    previous_name = id;
                }
            } else {
                push_vlq(&mut segments, column);
            }
        }
        let names_len: usize = names.iter().map(|name| name.len() + 3).sum();
        let capacity =
            segments.len() + names_len + content.map_or(0, str::len) + source.len() + 128;
        let mut json = Vec::with_capacity(capacity);
        json.extend_from_slice(br#"{"version":3,"file":"#);
        json_escape_simd::escape_into(INDEX_FILENAME, &mut json);
        json.extend_from_slice(b",\"names\":[");
        for (index, name) in names.iter().enumerate() {
            if index != 0 {
                json.push(b',');
            }
            json_escape_simd::escape_into(name, &mut json);
        }
        json.extend_from_slice(br#"],"sources":["#);
        json_escape_simd::escape_into(source, &mut json);
        if let Some(content) = content {
            json.extend_from_slice(br#"],"sourcesContent":["#);
            json_escape_simd::escape_into(content, &mut json);
        }
        json.extend_from_slice(br#"],"mappings":""#);
        json.extend_from_slice(&segments);
        json.extend_from_slice(br#""}"#);
        String::from_utf8(json).expect("invalid source map UTF-8")
    }
}

const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn delta(next: u32, previous: u32) -> u64 {
    u64::from(next.abs_diff(previous)) * 2 + u64::from(next < previous)
}

fn push_vlq(segments: &mut Vec<u8>, mut delta: u64) {
    while delta >= 32 {
        segments.push(DIGITS[32 + (delta as usize & 31)]);
        delta >>= 5;
    }
    segments.push(DIGITS[delta as usize]);
}

pub fn source_map(
    module: &Module,
    root: &SyntaxNode,
    stabilized: &StabilizedModule,
    source: &str,
) -> SourceMap {
    #[cfg(target_arch = "x86_64")]
    if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("popcnt") {
        return unsafe { block_source_map(module, root, stabilized, source) };
    }
    thread_local! {
        static LINES: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
    }
    LINES.with_borrow_mut(|lines| {
        lines.clear();
        lines.push(0);
        lines.extend(memchr::memchr_iter(b'\n', source.as_bytes()).map(|index| index as u32 + 1));
        let mut line = 0;
        let mut start = 0;
        let mut end = 0;
        let ascii = source.is_ascii();
        let mut line_ascii = ascii;
        let mut wide = None;
        resolve_mappings(module, root, stabilized, |offset| {
            let offset = u32::from(offset);
            if !(start..end).contains(&offset) {
                line = lines.partition_point(|&start| start <= offset) - 1;
                start = lines[line];
                end = lines.get(line + 1).copied().unwrap_or(u32::MAX);
                line_ascii = ascii
                    || source.as_bytes()[start as usize..(end as usize).min(source.len())]
                        .is_ascii();
            }
            let line = line as u32;
            let mut col = offset - start;
            if !line_ascii {
                let index = wide.get_or_insert_with(|| LineIndex::new(source));
                col = index.to_wide(WideEncoding::Utf16, LineCol { line, col })?.col;
            }
            Some(ResolvedPosition::new(line, col))
        })
    })
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,popcnt")]
unsafe fn block_source_map(
    module: &Module,
    root: &SyntaxNode,
    stabilized: &StabilizedModule,
    source: &str,
) -> SourceMap {
    use std::arch::x86_64::*;

    struct Block {
        newlines: u64,
        excess: u64,
        start: Position,
    }
    impl Block {
        #[inline(always)]
        fn position(&self, prefix: u64, length: u32) -> Position {
            let newlines = self.newlines & prefix;
            let excess = self.excess & prefix;
            if newlines == 0 {
                return Position {
                    line: self.start.line,
                    column: self.start.column + (length - excess.count_ones()),
                };
            }
            let tail = newlines.leading_zeros();
            let column = length + tail - 64 - (excess & !(u64::MAX >> tail)).count_ones();
            Position { line: self.start.line + newlines.count_ones(), column }
        }
    }
    thread_local! {
        static BLOCKS: RefCell<Vec<Block>> = const { RefCell::new(Vec::new()) };
    }
    BLOCKS.with_borrow_mut(|blocks| {
        blocks.clear();
        let mut start = Position { line: 0, column: 0 };
        let (chunks, tail) = source.as_bytes().as_chunks::<64>();
        blocks.reserve(chunks.len() + 1);
        let mut carry = 0;
        let mut masks = |bytes: __m256i| {
            let newlines =
                _mm256_movemask_epi8(_mm256_cmpeq_epi8(bytes, _mm256_set1_epi8(10))) as u32;
            let continuation =
                _mm256_movemask_epi8(_mm256_cmpgt_epi8(_mm256_set1_epi8(-64), bytes)) as u32;
            let four = _mm256_movemask_epi8(_mm256_cmpeq_epi8(
                _mm256_and_si256(bytes, _mm256_set1_epi8(-8)),
                _mm256_set1_epi8(-16),
            )) as u32;
            let excess = continuation & !((four << 1) | carry);
            carry = four >> 31;
            (u64::from(newlines), u64::from(excess))
        };
        let mut block = |chunk: &[u8; 64], start| {
            let first = masks(unsafe { _mm256_loadu_si256(chunk.as_ptr().cast()) });
            let second = masks(unsafe { _mm256_loadu_si256(chunk[32..].as_ptr().cast()) });
            Block {
                newlines: first.0 | (second.0 << 32),
                excess: first.1 | (second.1 << 32),
                start,
            }
        };
        for chunk in chunks {
            let record = block(chunk, start);
            start = record.position(u64::MAX, 64);
            blocks.push(record);
        }
        let mut bytes = [0; 64];
        bytes[..tail.len()].copy_from_slice(tail);
        blocks.push(block(&bytes, start));
        resolve_mappings(module, root, stabilized, |offset| {
            let offset = u32::from(offset);
            let block = &blocks[(offset / 64) as usize];
            let length = offset % 64;
            let position = block.position((1u64 << length) - 1, length);
            Some(ResolvedPosition::new(position.line, position.column))
        })
    })
}

fn resolve_mappings(
    module: &Module,
    root: &SyntaxNode,
    stabilized: &StabilizedModule,
    mut position: impl FnMut(TextSize) -> Option<ResolvedPosition>,
) -> SourceMap {
    let index_mappings = module.files().index_mappings();
    let mut origins = [None; 64];
    let mut cached_positions = [ResolvedPosition::UNMAPPED; 64];
    let positions = index_mappings.mappings.iter().map(|mapping| {
        mapping.origin.map_or(ResolvedPosition::UNMAPPED, |origin| {
            let mut resolve = || {
                stabilized
                    .first_unannotated_token_start(origin, root)
                    .and_then(&mut position)
                    .unwrap_or(ResolvedPosition::UNMAPPED)
            };
            let index = FxBuildHasher.hash_one(origin) as usize % cached_positions.len();
            if origins[index] == Some(origin) {
                let position = cached_positions[index];
                debug_assert_eq!(position, resolve());
                return position;
            }
            let position = resolve();
            origins[index] = Some(origin);
            cached_positions[index] = position;
            position
        })
    });
    SourceMap {
        mappings: Arc::new(CompactMappings {
            origins: Arc::clone(index_mappings),
            positions: positions.collect(),
            decoded: OnceLock::new(),
        }),
    }
}
