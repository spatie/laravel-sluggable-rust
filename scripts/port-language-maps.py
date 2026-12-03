#!/usr/bin/env python3
"""Generate language-specific transliteration maps from MIT-licensed portable-ascii."""

import json
import re
import subprocess
import sys
from pathlib import Path

upstream = Path(sys.argv[1])
revision = subprocess.check_output(["git", "-C", str(upstream), "rev-parse", "HEAD"], text=True).strip()
text = (upstream / "src/voku/helper/data/ascii_by_languages.php").read_text()
maps = {}
language = None
literal = r"'((?:\\.|[^'\\])*)'"
for line in text.splitlines():
    if match := re.fullmatch(r"    " + literal + r" => \[", line):
        language = match[1]
        maps[language] = []
    elif language in {" ", "msword", "currency_short"}:
        continue
    elif match := re.fullmatch(r"\s+" + literal + r"\s*=>\s*" + literal + r",?", line):
        decode = lambda value: value.replace("\\'", "'").replace("\\\\", "\\")
        maps[language].append((decode(match[1]), decode(match[2])))
    elif line.strip() and not line.strip().startswith(("//", "<?php", "return [", "]")):
        raise SystemExit(f"Unparsed upstream line: {line}")

license = (upstream / "LICENSE.txt").read_text() if (upstream / "LICENSE.txt").exists() else (upstream / "LICENSE").read_text()
lines = [f"// Generated from voku/portable-ascii {revision}.", "// Regenerate with scripts/port-language-maps.py; do not edit by hand."]
lines += ["// " + line if line else "//" for line in license.splitlines()]
lines += ["", "pub(crate) fn language_map(language: &str) -> &'static [(&'static str, &'static str)] {", "    match language {"]
for language, pairs in maps.items():
    if language in {" ", "msword", "currency_short"}:
        continue
    pairs.sort(key=lambda pair: len(pair[0].encode()), reverse=True)
    lines.append(f"        {json.dumps(language)} => &[")
    for source, target in pairs:
        lines.append(f"            ({json.dumps(source, ensure_ascii=False)}, {json.dumps(target, ensure_ascii=False)}),")
    lines.append("        ],")
lines += ["        _ => &[],", "    }", "}", ""]
Path("src/language_maps.rs").write_text("\n".join(lines))
print(f"Generated {len(maps)} language maps from {revision}")
