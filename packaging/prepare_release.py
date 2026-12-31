import json
from pathlib import Path
import re
import sys


def prepare(directory, channel, version):
    if '+' not in version:
        return
    core, metadata = version.split('+', 1)
    assert re.fullmatch(r'[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*', metadata), 'Invalid build metadata'
    feed_path = directory / f'releases.{channel}.json'
    assets_path = directory / f'assets.{channel}.json'
    feed = json.loads(feed_path.read_text(encoding='utf-8'))
    assets = json.loads(assets_path.read_text(encoding='utf-8'))
    renamed = {}
    for asset in feed['Assets']:
        if asset['Version'] != version:
            continue
        old = asset['FileName']
        assert old == Path(old).name and '/' not in old and '\\' not in old, 'Unsafe asset filename'
        marker = f'-{core}-'
        if f'-{version}-' in old:
            continue
        assert marker in old and old.endswith('.nupkg'), 'Unexpected package filename'
        new = old.replace(marker, f'-{version}-', 1)
        assert not (directory / new).exists(), f'Package already exists: {new}'
        renamed[old] = new
        asset['FileName'] = new
    for asset in assets:
        name = asset['RelativeFileName']
        asset['RelativeFileName'] = renamed.get(name, name)
    for old, new in renamed.items():
        (directory / old).rename(directory / new)
    for path in directory.glob('RELEASES*'):
        text = path.read_text(encoding='utf-8-sig')
        lines = [line for line in text.splitlines()
                 if len(line.split()) < 2 or line.split()[1] not in renamed]
        path.write_text('\n'.join(lines) + ('\n' if lines else ''), encoding='utf-8-sig')
    feed_path.write_text(json.dumps(feed, indent=2) + '\n', encoding='utf-8')
    assets_path.write_text(json.dumps(assets, indent=2) + '\n', encoding='utf-8')


if __name__ == '__main__':
    prepare(Path(sys.argv[1]), sys.argv[2], sys.argv[3])
