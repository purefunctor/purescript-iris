import re
from pathlib import Path


directory = Path(__file__).resolve().parent
schema = (directory.parent / 'compiler-frontend/syntax/src/cst.rs').read_text()
schema = re.sub(r'//[^\n]*', '', schema)
definitions = re.findall(r'(\w+)!\((.*?)\);', schema, re.S)
nodes = []
unions = {}
methods = []
for macro, body in definitions:
    if macro == 'create_cst_struct':
        nodes.extend(re.findall(r'\w+', body))
        continue
    owner, *items = map(str.strip, body.split('|'))
    if macro in ('create_cst_enum', 'create_cst_union'):
        unions[owner] = items
        if macro == 'create_cst_enum':
            nodes.extend(items)
        continue
    for item in items:
        name, target = item.split('() -> ')
        methods.append((macro, owner, name, target))

lines = ['namespace iris_blood', '']
for node in nodes:
    lines.append(f'@derive(Copy, Eq) pub struct {node} {{ pub id: u32 }}')

for union, variants in unions.items():
    lines.extend(['', '@derive(Copy, Eq)', f'pub enum {union} {{'])
    for variant in variants:
        lines.append(f'    {variant}({variant}),')
    lines.extend(['}', '', f'pub fn {union}.cast(kind: Kind, id: u32) -> Option<{union}> {{', '    match kind {'])
    for variant in variants:
        lines.append(f'        .{variant} => .Some(.{variant}({variant} {{ id }})),')
    lines.extend(['        _ => .None,', '    }', '}'])

for macro, owner, name, target in methods:
    multiple = macro in ('has_children', 'has_tokens')
    wrapper = 'Vec' if multiple else 'Option'
    if macro.startswith('has_token'):
        result = 'u32'
        condition = 'is_lower(kind)' if target == 'names::LOWER' else f'kind == .{target}'
        cast = f'if {condition} {{ .Some(id) }} else {{ .None }}'
    elif target in unions:
        result = target
        cast = f'{target}.cast(kind, id)'
    else:
        assert target in nodes, target
        result = target
        cast = f'if kind == .{target} {{ .Some({target} {{ id }}) }} else {{ .None }}'
    select = 'select_children' if multiple else 'select_child'
    lines.extend(['', f'pub fn {owner}.{name}(node: {owner}, tree: Tree) -> {wrapper}<{result}> {{',
                  f'    tree.{select}<{result}>(node.id) {{ kind, id => {cast} }}', '}'])

(directory / 'cst.blood').write_text('\n'.join(lines) + '\n')
