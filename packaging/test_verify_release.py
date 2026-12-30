import hashlib
import json
from pathlib import Path
import tempfile
import unittest
import zipfile

from verify_release import verify


class ReleaseTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.package = self.root / 'kirifiles-full.nupkg'
        with zipfile.ZipFile(self.package, 'w') as package:
            package.writestr('kirifiles.nuspec', '<package/>')
            package.writestr('lib/app/kirifiles.AppImage', b'test payload')
        self.asset = {
            'Type': 'Full', 'Version': '0.1.0', 'FileName': self.package.name,
            'Size': self.package.stat().st_size,
            'SHA256': hashlib.sha256(self.package.read_bytes()).hexdigest(),
        }

    def write_feed(self, channel='linux'):
        (self.root / f'releases.{channel}.json').write_text(json.dumps({'Assets': [self.asset]}))

    def windows_package(self, with_docs):
        files = ['kirifiles.exe', 'kirilook.exe', 'kirifiles_dialog.dll', 'LICENSE', 'PRIVACY.md', 'README.md']
        if with_docs:
            files += ['docs/installation.md', 'docs/updates.md', 'docs/screenshots/kirifiles.svg', 'docs/screenshots/preview-linux.png']
        with zipfile.ZipFile(self.package, 'w') as package:
            package.writestr('kirifiles.nuspec', '<package/>')
            for name in files:
                package.writestr('lib/app/' + name, b'test payload')
        self.asset['Size'] = self.package.stat().st_size
        self.asset['SHA256'] = hashlib.sha256(self.package.read_bytes()).hexdigest()
        self.write_feed('win')

    def test_windows_package_includes_readme_dependencies(self):
        self.windows_package(True)
        verify(self.root, 'win', '0.1.0')

    def test_windows_package_without_user_guide_is_rejected(self):
        self.windows_package(False)
        with self.assertRaisesRegex(AssertionError, 'docs/installation.md'):
            verify(self.root, 'win', '0.1.0')

    def test_complete_package_is_accepted(self):
        self.write_feed()
        verify(self.root, 'linux', '0.1.0')

    def test_changed_package_is_rejected(self):
        self.write_feed()
        self.package.write_bytes(self.package.read_bytes().replace(b'test payload', b'evil payload'))
        with self.assertRaisesRegex(AssertionError, 'SHA-256'):
            verify(self.root, 'linux', '0.1.0')

    def test_paths_outside_release_directory_are_rejected(self):
        self.asset['FileName'] = '../kirifiles-full.nupkg'
        self.write_feed()
        with self.assertRaisesRegex(AssertionError, 'Unsafe'):
            verify(self.root, 'linux', '0.1.0')

    def test_wrong_version_is_rejected(self):
        self.write_feed()
        with self.assertRaisesRegex(AssertionError, 'one full'):
            verify(self.root, 'linux', '0.1.1')


if __name__ == '__main__':
    unittest.main()
