use std::collections::BTreeMap;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::{env, fs};

const TYPES: &str = r#"#include "iris.h"

typedef struct iris_case_mapping {
  uint32_t code_point;
  uint32_t length;
  uint32_t mapped[3];
} iris_case_mapping;

typedef struct iris_case_range {
  uint32_t first;
  uint32_t last;
} iris_case_range;
"#;

const LOOKUPS: &str = r#"static uint32_t mapped_code_points(const iris_case_mapping table[], uint32_t count, uint32_t code_point, uint32_t mapped[3]) {
  uint32_t low = 0;
  uint32_t high = count;
  while (low < high) {
    uint32_t middle = (low + high) / 2;
    if (table[middle].code_point < code_point) {
      low = middle + 1;
    } else {
      high = middle;
    }
  }
  if (low < count && table[low].code_point == code_point) {
    for (uint32_t index = 0; index < table[low].length; index++) mapped[index] = table[low].mapped[index];
    return table[low].length;
  }
  mapped[0] = code_point;
  return 1;
}

static bool in_ranges(const iris_case_range table[], uint32_t count, uint32_t code_point) {
  uint32_t low = 0;
  uint32_t high = count;
  while (low < high) {
    uint32_t middle = (low + high) / 2;
    if (table[middle].last < code_point) {
      low = middle + 1;
    } else {
      high = middle;
    }
  }
  return low < count && table[low].first <= code_point;
}

uint32_t iris_case_upper(uint32_t code_point, uint32_t mapped[3]) {
  return mapped_code_points(upper_mappings, sizeof upper_mappings / sizeof upper_mappings[0], code_point, mapped);
}

uint32_t iris_case_lower(uint32_t code_point, uint32_t mapped[3]) {
  return mapped_code_points(lower_mappings, sizeof lower_mappings / sizeof lower_mappings[0], code_point, mapped);
}

bool iris_case_cased(uint32_t code_point) {
  return in_ranges(cased_ranges, sizeof cased_ranges / sizeof cased_ranges[0], code_point);
}

bool iris_case_ignorable(uint32_t code_point) {
  return in_ranges(case_ignorable_ranges, sizeof case_ignorable_ranges / sizeof case_ignorable_ranges[0], code_point);
}
"#;

type Mappings = BTreeMap<u32, Vec<u32>>;

struct Range {
    first: u32,
    last: u32,
}

fn main() -> Result<(), Box<dyn Error>> {
    let Some(directory) = env::args_os().nth(1).map(PathBuf::from) else {
        return Err("usage: export-case-tables <unicode-character-database>".into());
    };

    let unicode_data = fs::read_to_string(directory.join("UnicodeData.txt"))?;
    let special_casing = fs::read_to_string(directory.join("SpecialCasing.txt"))?;
    let properties = fs::read_to_string(directory.join("DerivedCoreProperties.txt"))?;

    let (upper, lower) = case_mappings(&unicode_data, &special_casing)?;
    let cased = property_ranges(&properties, "Cased")?;
    let ignorable = property_ranges(&properties, "Case_Ignorable")?;

    let sections = [
        TYPES.to_string(),
        mapping_table("upper_mappings", &upper),
        mapping_table("lower_mappings", &lower),
        range_table("cased_ranges", &cased),
        range_table("case_ignorable_ranges", &ignorable),
        LOOKUPS.to_string(),
    ];

    let output = Path::new(env!("CARGO_MANIFEST_DIR")).join("foreign/Data.String.Common.Case.c");
    fs::write(output, sections.join("\n"))?;
    Ok(())
}

fn case_mappings(
    unicode_data: &str,
    special_casing: &str,
) -> Result<(Mappings, Mappings), Box<dyn Error>> {
    let mut upper = Mappings::new();
    let mut lower = Mappings::new();

    for line in unicode_data.lines() {
        let fields: Vec<_> = line.split(';').collect();
        let [code_point, .., simple_upper, simple_lower, _] = fields[..] else {
            return Err(format!("malformed UnicodeData.txt line: {line}").into());
        };
        let code_point = u32::from_str_radix(code_point, 16)?;
        if !simple_upper.is_empty() {
            upper.insert(code_point, code_points(simple_upper)?);
        }
        if !simple_lower.is_empty() {
            lower.insert(code_point, code_points(simple_lower)?);
        }
    }

    for line in data_lines(special_casing) {
        let fields: Vec<_> = line.split(';').map(str::trim).collect();
        let [code_point, full_lower, _, full_upper, condition, ..] = fields[..] else {
            return Err(format!("malformed SpecialCasing.txt line: {line}").into());
        };
        if !condition.is_empty() {
            continue;
        }
        let code_point = u32::from_str_radix(code_point, 16)?;
        upper.insert(code_point, code_points(full_upper)?);
        lower.insert(code_point, code_points(full_lower)?);
    }

    upper.retain(|code_point, mapped| mapped[..] != [*code_point]);
    lower.retain(|code_point, mapped| mapped[..] != [*code_point]);
    Ok((upper, lower))
}

fn property_ranges(properties: &str, property: &str) -> Result<Vec<Range>, Box<dyn Error>> {
    let mut ranges = vec![];
    for line in data_lines(properties) {
        let fields: Vec<_> = line.split(';').map(str::trim).collect();
        let [span, name, ..] = fields[..] else {
            return Err(format!("malformed DerivedCoreProperties.txt line: {line}").into());
        };
        if name != property {
            continue;
        }
        let (first, last) = span.split_once("..").unwrap_or((span, span));
        let first = u32::from_str_radix(first, 16)?;
        let last = u32::from_str_radix(last, 16)?;
        ranges.push(Range { first, last });
    }
    ranges.sort_by_key(|range| range.first);

    let mut merged: Vec<Range> = vec![];
    for range in ranges {
        match merged.last_mut() {
            Some(previous) if range.first <= previous.last + 1 => {
                previous.last = previous.last.max(range.last);
            }
            _ => merged.push(range),
        }
    }
    Ok(merged)
}

fn data_lines(source: &str) -> impl Iterator<Item = &str> {
    let lines = source.lines().map(|line| line.split('#').next().unwrap_or_default().trim());
    lines.filter(|line| !line.is_empty())
}

fn code_points(field: &str) -> Result<Vec<u32>, Box<dyn Error>> {
    let mut code_points = vec![];
    for code_point in field.split_whitespace() {
        code_points.push(u32::from_str_radix(code_point, 16)?);
    }
    Ok(code_points)
}

fn mapping_table(name: &str, mappings: &Mappings) -> String {
    let mut table = format!("static const iris_case_mapping {name}[] = {{\n");
    for (code_point, mapped) in mappings {
        let length = mapped.len();
        let mut padded = [0; 3];
        padded[..length].copy_from_slice(mapped);
        let [first, second, third] = padded;
        table.push_str(&format!(
            "  {{0x{code_point:X}, {length}, {{0x{first:X}, 0x{second:X}, 0x{third:X}}}}},\n"
        ));
    }
    table.push_str("};\n");
    table
}

fn range_table(name: &str, ranges: &[Range]) -> String {
    let mut table = format!("static const iris_case_range {name}[] = {{\n");
    for Range { first, last } in ranges {
        table.push_str(&format!("  {{0x{first:X}, 0x{last:X}}},\n"));
    }
    table.push_str("};\n");
    table
}
