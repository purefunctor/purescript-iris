use std::hash::BuildHasher;
use std::sync::{Arc, OnceLock};

use functional::tree::Origin;
use line_index::{LineCol, LineIndex, WideEncoding};
use rustc_hash::{FxBuildHasher, FxHashMap};
use smallvec::SmallVec;
use smol_str::SmolStr;
use stabilizing::StabilizedModule;
use syntax::{SyntaxNode, TextRange};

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
    const REPEATED: ResolvedPosition = ResolvedPosition(1);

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
        self.origins.mappings.iter().zip(&self.positions).filter_map(|(mapping, &position)| {
            if position == ResolvedPosition::REPEATED {
                return None;
            }
            let source = position.position();
            let name = source.and(mapping.name).map(|id| id.resolve(&self.origins.names));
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
        let mut json =
            Vec::with_capacity(segments.len() + content.map_or(0, str::len) + source.len() + 128);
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
    line_index: &LineIndex,
) -> SourceMap {
    let index_mappings = module.files().index_mappings();
    let mut cached_positions = [None; 64];
    let mut last_line = (0, TextRange::default());
    let mut previous_mapping = None;
    let positions = index_mappings.mappings.iter().map(|mapping| {
        let OriginMapping { generated, origin, name } = *mapping;
        let source = origin.map_or(ResolvedPosition::UNMAPPED, |origin| {
            let mut resolve = || {
                origin_position(origin, root, stabilized, line_index, &mut last_line)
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
        });
        let name = if source == ResolvedPosition::UNMAPPED { None } else { name };
        if let Some((line, previous_source, previous_name)) = previous_mapping
            && line == generated.line
            && previous_source == source
            && NameIndex::equal(previous_name, name, &index_mappings.names)
        {
            return ResolvedPosition::REPEATED;
        }
        previous_mapping = Some((generated.line, source, name));
        source
    });
    SourceMap {
        mappings: Arc::new(CompactMappings {
            origins: Arc::clone(index_mappings),
            positions: positions.collect(),
            decoded: OnceLock::new(),
        }),
    }
}

fn origin_position(
    origin: Origin,
    root: &SyntaxNode,
    stabilized: &StabilizedModule,
    line_index: &LineIndex,
    last_line: &mut (u32, TextRange),
) -> Option<ResolvedPosition> {
    let node = origin.syntax_node(stabilized, root)?;
    let offset = node.first_unannotated_token_start()?;
    let line_col = if last_line.1.contains(offset) {
        let col = (offset - last_line.1.start()).into();
        let line_col = LineCol { line: last_line.0, col };
        debug_assert_eq!(line_col, line_index.line_col(offset));
        line_col
    } else {
        let line_col = line_index.line_col(offset);
        *last_line = (line_col.line, line_index.line(line_col.line)?);
        line_col
    };
    let position = line_index.to_wide(WideEncoding::Utf16, line_col)?;
    Some(ResolvedPosition::new(position.line, position.col))
}
