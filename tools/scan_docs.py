import pathlib
import sys

CJK = [
    (0x3000, 0x303F),
    (0x3040, 0x30FF),
    (0x3400, 0x4DBF),
    (0x4E00, 0x9FFF),
    (0xAC00, 0xD7AF),
    (0xF900, 0xFAFF),
    (0xFF00, 0xFFEF),
]

ROOT = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "docs")


def is_cjk(ch):
    code = ord(ch)
    return any(start <= code <= end for start, end in CJK)


for path in sorted(ROOT.rglob("*.md")):
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if any(is_cjk(ch) for ch in line):
            print(f"{path}:{number}: {line.strip()}")
