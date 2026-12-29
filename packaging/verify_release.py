import hashlib
import json
from pathlib import Path
import sys
import zipfile


def verify(directory, channel, version):
    assets = json.loads((directory / f'releases.{channel}.json').read_text(encoding='utf-8'))['Assets']
    full = [asset for asset in assets if asset['Type'] == 'Full' and asset['Version'] == version]
    assert len(full) == 1, 'Expected one full update package for this version'
    for asset in assets:
        name = asset['FileName']
        assert name == Path(name).name and '/' not in name and '\\' not in name, 'Unsafe asset filename'
        package = directory / name
        assert package.stat().st_size == asset['Size'], f'Wrong size for {name}'
        digest = hashlib.sha256()
        with package.open('rb') as file:
            for chunk in iter(lambda: file.read(1024 * 1024), b''):
                digest.update(chunk)
        actual = digest.hexdigest()
        assert actual.lower() == asset['SHA256'].lower(), f'Wrong SHA-256 for {name}'
    with zipfile.ZipFile(directory / full[0]['FileName']) as package:
        assert package.testzip() is None, 'Corrupt update archive'
        names = package.namelist()
        assert any(name.endswith('.nuspec') for name in names), 'Missing update manifest'
        if channel == 'linux':
            assert any(name.endswith('.AppImage') for name in names), 'Missing AppImage payload'
        else:
            for suffix in ['kirifiles.exe', 'kirilook.exe', 'kirifiles_dialog.dll', 'LICENSE', 'PRIVACY.md', 'README.md', 'docs/installation.md', 'docs/updates.md', 'docs/screenshots/kirifiles.svg', 'docs/screenshots/preview-linux.png']:
                assert any(name.endswith('/' + suffix) for name in names), f'Missing {suffix}'
    print(f'Update feed verified for {channel} {version}, {len(assets)} package(s)')


if __name__ == '__main__':
    verify(Path(sys.argv[1]), sys.argv[2], sys.argv[3])
