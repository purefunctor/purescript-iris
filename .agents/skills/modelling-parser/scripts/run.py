import argparse
import json
from pathlib import Path
import re
import shutil
import subprocess
import tempfile


def instrument(src):
    rules = []
    for path in sorted(src.rglob('*.rs')):
        if path.stem in ('lib', 'builder'):
            continue

        def enter(match):
            rules.append(f'{path.stem}::{match[1]}')
            return match[0] + f'\n    let _rule = crate::trace::enter({len(rules) - 1});'

        text = path.read_text()
        pattern = r'\bfn (\w+)\(\s*p: &(?:mut )?Parser\b[^{};]*\{'
        text = re.sub(pattern, enter, text)
        if path.stem == 'parser':
            for anchor, hook in [
                ('let fuel = self.fuel.get();', 'look(self.index, index)'),
                ('self.index += 1;', 'advance()'),
                ('self.index = snapshot.index;', 'rewind(self.index - snapshot.index)'),
                ('let token_index = self.index;', 'start()'),
                ('fn cancel(&mut self, parser: &mut Parser) {', 'cancel()'),
            ]:
                if text.count(anchor) != 1:
                    raise ValueError(f'Check parser.rs trace point: {anchor}')
                probe = f'crate::trace::{hook};'
                text = text.replace(anchor, f'{anchor} {probe}' if anchor.endswith('{') else f'{probe} {anchor}')
        path.write_text(text)
    if not rules or len(set(rules)) != len(rules):
        raise ValueError('Check rule names and signatures')
    with (src / 'lib.rs').open('a') as lib:
        lib.write(f'\nconst RULES: [&str; {len(rules)}] = {json.dumps(rules)};\n')
        lib.write(Path(__file__).with_name('model.rs').read_text())


def run():
    cli = argparse.ArgumentParser(description='Check type precedence and measure parser rule costs')
    cli.add_argument('corpus', type=Path, nargs='?', default=Path('compiler-frontend/parsing/tests/parser'))
    cli.add_argument('--candidate', type=Path, default=Path('compiler-frontend/parsing/src'),
                     help='Parser src tree to compare with the current checkout')
    args = cli.parse_args()
    files = sorted(args.corpus.rglob('*.purs'))
    if not files:
        cli.error(f'No .purs files under {args.corpus}')
    build = subprocess.check_output(['cargo', 'build', '--release', '--locked', '-p', 'parsing',
                                     '--message-format=json'], text=True)
    deps = {}
    for line in build.splitlines():
        item = json.loads(line)
        if item['reason'] == 'compiler-artifact':
            for file in item['filenames']:
                if file.endswith('.rlib'):
                    deps[item['target']['name']] = file
    with tempfile.TemporaryDirectory() as directory:
        src = Path(directory) / 'src'
        shutil.copytree(args.candidate, src)
        instrument(src)
        exe = src / 'model'
        command = ['rustc', '--edition=2024', '-O', src / 'lib.rs', '-o', exe,
                   '-L', f'dependency={Path(deps["parsing"]).parent / "deps"}']
        for dep in ['parsing', 'syntax', 'lexing', 'smol_str', 'building_types', 'smallvec']:
            command.extend(['--extern', f'{dep}={deps[dep]}'])
        subprocess.run(command, check=True)
        subprocess.run([exe], input='\n'.join(map(str, files)), text=True, check=True)


if __name__ == '__main__':
    run()
