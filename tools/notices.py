#!/usr/bin/env python3
"""Collect unmodified dependency notices from the local Cargo source cache."""

from collections import defaultdict
import json
from pathlib import Path
import re
import subprocess
import sys

target = sys.argv[1]
out = Path(sys.argv[2])
packages = json.loads(subprocess.check_output([
    "cargo", "metadata", "--locked", "--offline", "--format-version", "1",
    "--filter-platform", target,
]))["packages"]

# Include the build dependencies as well. Keep license texts shared by
# different crates once, with all applicable crates named above each text.
notices = defaultdict(list)
project = Path(__file__).resolve().parents[1]
ledger = [
    "DARKPOLE  /  THE HOLLOW KING",
    "Third-party Rust packages for " + target,
    "Includes transitive and build-time dependencies.",
    "The fonts have separate notices in this directory.",
    "",
]
for crate in sorted(packages, key=lambda p: (p["name"], p["version"])):
    if crate["name"] == "darkpole":
        continue
    name = crate["name"]
    version = crate["version"]
    credit = name + " " + version
    source = Path(crate["manifest_path"]).parent
    # Cargo manifests can name a custom license file. Conventional names
    # are also found in vendored copies and in directories named 'licenses'.
    files = set()
    if crate["license_file"]:
        files.add(source / crate["license_file"])
    for item in source.iterdir():
        if re.match(r"^(licen[cs]e|copying|copyright|unlicense|notice)", item.name, re.I):
            if item.is_file():
                files.add(item)
            elif item.is_dir():
                files.update(p for p in item.rglob("*") if p.is_file())
    if not files:
        # These crates specify a license in Cargo.toml but omit the text
        # from their archive. Supply the corresponding standard text.
        licenses = crate["license"] or ""
        fallback = next(key for key in ("CC0-1.0", "Apache-2.0") if key in licenses)
        files.add(project / "assets" / "licenses" / (fallback + ".txt"))
    for path in sorted(files):
        text = path.read_text(encoding="utf8", errors="replace").strip()
        if text and credit not in notices[text]:
            notices[text].append(credit)
    ledger.append(credit + "    " + (crate["license"] or "See supplied notice"))
    if crate["authors"]:
        ledger.append("  " + ", ".join(crate["authors"]))
    ledger.append(f"  https://crates.io/crates/{name}/{version}")
    ledger.append("")

for text, credits in notices.items():
    ledger.extend(["=" * 78, ", ".join(credits), "", text, ""])
out.write_text("\n".join(ledger), encoding="utf8")
