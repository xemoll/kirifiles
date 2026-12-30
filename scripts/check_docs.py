from pathlib import Path
from html.parser import HTMLParser
import re
from urllib.parse import unquote, urlsplit

root = Path(__file__).resolve().parent.parent


def targets(text):
    text = re.sub(r'(?ms)^(`{3,}|~{3,})[^\n]*\n.*?^\1[^\n]*(?:\n|$)', '', text)
    text = re.sub(r'`[^`\n]+`', '', text)
    result = re.findall(r'!?\[[^\]\n]*\]\(([^\s)]+)(?:\s+"[^"]*")?\)', text)

    class Links(HTMLParser):
        def handle_starttag(self, tag, attrs):
            for name, value in attrs:
                if name in {'href', 'src'} and value:
                    result.append(value)

    Links().feed(text)
    return result


assert targets('```md\n[example](missing.md)\n```\n[real](README.md)') == ['README.md']
assert targets('`[example](missing.md)` <img src="icon.svg">') == ['icon.svg']
broken = []
links = 0
paths = [*root.glob('*.md'), *root.glob('docs/**/*.md'), *root.glob('.github/**/*.md'), root / 'services/reports/README.md']
for path in paths:
    for target in targets(path.read_text()):
        parsed = urlsplit(target)
        if parsed.scheme or target.startswith('//') or not parsed.path:
            continue
        links += 1
        destination = path.parent / unquote(parsed.path)
        if not destination.exists():
            broken.append(f'{path.relative_to(root)} -> {target}')
print(f'Checked {len(paths)} documents and {links} local links')
print('\n'.join(broken) if broken else 'No missing local targets')
raise SystemExit(bool(broken))
