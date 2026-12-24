"""Write a large vault to measure on: the fixture, copied many times.

    python3 make_vault.py <fixture> <output> <copies>

Copies share the top folders: `film/Dune.md` becomes `film/0000/Dune.md`,
`film/0001/Dune.md` and so on. Links get the number of their copy, so each one
resolves, or fails to, as it does in the fixture.
"""

import re
import sys
from pathlib import Path

WIKILINK = re.compile(r"\[\[([^\]|#]+)")
MARKDOWN_LINK = re.compile(r"\]\(\.\./(\w+)/")


def in_copy(path: str, copy: str) -> str:
    """Put the number of the copy before the name, after the top folder if any."""
    top, slash, rest = path.partition("/")
    return f"{top}/{copy}/{rest}" if slash else f"{copy}/{path}"


fixture, output, copies = Path(sys.argv[1]), Path(sys.argv[2]), int(sys.argv[3])
output.mkdir(parents=True)
(output / "mdvs.toml").write_bytes((fixture / "mdvs.toml").read_bytes())
notes = {str(path.relative_to(fixture)): path.read_text() for path in fixture.rglob("*.md")}
for number in range(copies):
    copy = f"{number:04}"
    for path, text in notes.items():
        text = WIKILINK.sub(lambda link: f"[[{in_copy(link[1], copy)}", text)
        text = MARKDOWN_LINK.sub(lambda link: f"](../../{link[1]}/{copy}/", text)
        target = output / in_copy(path, copy)
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text)
