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

fn resolve_mappings(
    module: &Module,
    root: &SyntaxNode,
    stabilized: &StabilizedModule,
    mut position: impl FnMut(TextSize) -> Option<ResolvedPosition>,
) -> SourceMap {
    let index_mappings = module.files().index_mappings();
    let mut cached_positions = [None; 64];
    let positions = index_mappings.mappings.iter().map(|mapping| {
        mapping.origin.map_or(ResolvedPosition::UNMAPPED, |origin| {
            let mut resolve = || {
                stabilized
                    .first_unannotated_token_start(origin, root)
                    .and_then(&mut position)
                    .unwrap_or(ResolvedPosition::UNMAPPED)
            };
            let index = FxBuildHasher.hash_one(origin) as usize % cached_positions.len();
            if let Some((cached, position)) = cached_positions[index]
                && cached == origin
            {
                debug_assert_eq!(position, resolve());
                return position;
            }
            let position = resolve();
            cached_positions[index] = Some((origin, position));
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
