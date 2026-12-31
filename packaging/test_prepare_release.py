import hashlib
import json
from pathlib import Path
import tempfile
import unittest
import zipfile

from prepare_release import prepare
from verify_release import verify


class PrepareTests(unittest.TestCase):
    def test_metadata_packages_have_unique_names_in_both_feeds(self):
        for channel in ['linux', 'win']:
            with self.subTest(channel=channel), tempfile.TemporaryDirectory() as temp:
                root = Path(temp)
                old = f'kirifiles-0.1.1-{channel}-full.nupkg'
                new = f'kirifiles-0.1.1+build.2-{channel}-full.nupkg'
                package = root / old
                with zipfile.ZipFile(package, 'w') as archive:
                    archive.writestr('kirifiles.nuspec', '<package/>')
                    archive.writestr('lib/app/kirifiles.AppImage', b'payload')
                asset = {'FileName': old, 'Version': '0.1.1+build.2', 'Type': 'Full',
                         'Size': package.stat().st_size, 'SHA256': hashlib.sha256(package.read_bytes()).hexdigest()}
                feed = root / f'releases.{channel}.json'
                assets = root / f'assets.{channel}.json'
                feed.write_text(json.dumps({'Assets': [asset]}))
                assets.write_text(json.dumps([{'RelativeFileName': old, 'Type': 'Full'},
                                             {'RelativeFileName': 'kirifiles.AppImage', 'Type': 'Portable'}]))
                legacy = root / ('RELEASES-linux' if channel == 'linux' else 'RELEASES')
                previous = 'ABCD kirifiles-0.1.0-full.nupkg 123'
                legacy.write_text(f'FFFF {old} 456\n{previous}\n', encoding='utf-8-sig')
                prepare(root, channel, '0.1.1+build.2')
                self.assertFalse(package.exists())
                self.assertTrue((root / new).is_file())
                self.assertEqual(json.loads(feed.read_text())['Assets'][0]['FileName'], new)
                self.assertEqual(json.loads(assets.read_text())[0]['RelativeFileName'], new)
                self.assertEqual(json.loads(assets.read_text())[1]['RelativeFileName'], 'kirifiles.AppImage')
                self.assertEqual(legacy.read_text(encoding='utf-8-sig'), previous + '\n')
                prepare(root, channel, '0.1.1+build.2')
                if channel == 'linux':
                    verify(root, channel, '0.1.1+build.2')

    def test_plain_versions_are_unchanged(self):
        with tempfile.TemporaryDirectory() as temp:
            prepare(Path(temp), 'linux', '0.1.1')
            self.assertEqual(list(Path(temp).iterdir()), [])

    def test_invalid_metadata_is_rejected_before_reading_files(self):
        with tempfile.TemporaryDirectory() as temp:
            with self.assertRaisesRegex(AssertionError, 'Invalid build metadata'):
                prepare(Path(temp), 'linux', '0.1.1+../escape')


if __name__ == '__main__':
    unittest.main()
