#!/usr/bin/env python3
"""Prepare a semantic-version release commit from Conventional Commits."""
from __future__ import annotations

import datetime as dt
import os
import re
import subprocess
import sys
import tomllib


def run(*args: str) -> str:
    return subprocess.check_output(args, text=True).strip()


def version_tuple(value: str) -> tuple[int, int, int]:
    if not re.fullmatch(r"\d+\.\d+\.\d+", value):
        raise SystemExit(f"Unsupported semantic version: {value}")
    return tuple(int(part) for part in value.split("."))


if os.environ.get("GITHUB_REF") not in (None, "refs/heads/main"):
    raise SystemExit("Versioning may only run from main.")

tags = run("git", "tag", "--list", "v[0-9]*", "--sort=-v:refname").splitlines()
tags = [tag for tag in tags if re.fullmatch(r"v\d+\.\d+\.\d+", tag)]
if not tags:
    raise SystemExit("No existing vMAJOR.MINOR.PATCH tag found.")

base_tag = tags[0]
records = run(
    "git", "log", f"{base_tag}..HEAD", "--format=%s%x1f%b%x1e"
).split("\x1e")

release_commits: list[tuple[str, str, bool]] = []
bump = 0  # 0 = none, 1 = patch, 2 = minor, 3 = major
pattern = re.compile(
    r"^(?P<type>[a-zA-Z0-9]+)(?:\([^)]+\))?(?P<breaking>!)?:\s*(?P<description>.+)$"
)

for record in records:
    record = record.strip("\n")
    if not record:
        continue
    subject, separator, body = record.partition("\x1f")
    if not separator:
        body = ""
    match = pattern.match(subject)
    if not match:
        continue

    commit_type = match.group("type").lower()
    breaking = bool(match.group("breaking")) or bool(
        re.search(r"(?im)^BREAKING[ -]CHANGE:", body)
    )
    if breaking:
        bump = max(bump, 3)
    elif commit_type == "feat":
        bump = max(bump, 2)
    elif commit_type in ("fix", "perf"):
        bump = max(bump, 1)
    else:
        continue

    release_commits.append((commit_type, subject, breaking))

if bump == 0:
    print(f"No release-worthy Conventional Commits found since {base_tag}.")
    if "GITHUB_OUTPUT" in os.environ:
        with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as output:
            output.write("should_release=false\n")
    sys.exit(0)

base = version_tuple(base_tag[1:])
if bump == 3:
    next_version = (base[0] + 1, 0, 0)
elif bump == 2:
    next_version = (base[0], base[1] + 1, 0)
else:
    next_version = (base[0], base[1], base[2] + 1)
version = ".".join(str(part) for part in next_version)

with open("Cargo.toml", "rb") as file:
    current_version = tomllib.load(file)["package"]["version"]
if version_tuple(current_version) >= next_version:
    print(
        f"Cargo.toml is already at {current_version}; "
        f"the calculated version is {version}. No version PR needed."
    )
    if "GITHUB_OUTPUT" in os.environ:
        with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as output:
            output.write("should_release=false\n")
    sys.exit(0)

with open("Cargo.toml", encoding="utf-8") as file:
    cargo_toml = file.read()
cargo_toml, replacements = re.subn(
    r'(?m)^version = "[^"]+"$',
    f'version = "{version}"',
    cargo_toml,
    count=1,
)
if replacements != 1:
    raise SystemExit("Could not safely update the package version in Cargo.toml.")
with open("Cargo.toml", "w", encoding="utf-8") as file:
    file.write(cargo_toml)

# Update only the root package entry in Cargo.lock; dependency versions stay pinned.
with open("Cargo.lock", "rb") as file:
    lockfile = tomllib.load(file)
lock_matches = [
    package for package in lockfile["package"]
    if package["name"] == "tmo-mirrors"
]
if len(lock_matches) != 1 or lock_matches[0]["version"] != current_version:
    raise SystemExit("Cargo.lock root package does not match Cargo.toml; refusing an unsafe update.")
with open("Cargo.lock", encoding="utf-8") as file:
    lock_text = file.read()
lock_text, lock_replacements = re.subn(
    r'(?m)(^\[\[package\]\]\nname = "tmo-mirrors"\nversion = ")[^"]+(")',
    rf'\g<1>{version}\g<2>',
    lock_text,
    count=1,
)
if lock_replacements != 1:
    raise SystemExit("Could not safely update the tmo-mirrors entry in Cargo.lock.")
with open("Cargo.lock", "w", encoding="utf-8") as file:
    file.write(lock_text)

sections: dict[str, list[str]] = {
    "Breaking": [],
    "Added": [],
    "Fixed": [],
    "Changed": [],
}
for commit_type, subject, breaking in release_commits:
    if breaking:
        sections["Breaking"].append(f"- {subject}")
    elif commit_type == "feat":
        sections["Added"].append(f"- {subject}")
    elif commit_type == "fix":
        sections["Fixed"].append(f"- {subject}")
    elif commit_type == "perf":
        sections["Changed"].append(f"- {subject}")

changelog_path = "CHANGELOG.md"
with open(changelog_path, encoding="utf-8") as file:
    changelog = file.read()
date = dt.datetime.now(dt.timezone.utc).date().isoformat()
section = [f"## [{version}] - {date}", ""]
for heading in ("Breaking", "Added", "Fixed", "Changed"):
    if sections[heading]:
        section.extend((f"### {heading}", "", *sections[heading], ""))
new_section = "\n".join(section).rstrip() + "\n\n"
insertion = changelog.find("\n## [")
if insertion == -1:
    changelog = changelog.rstrip() + "\n\n" + new_section
else:
    changelog = changelog[:insertion] + "\n\n" + new_section + changelog[insertion + 1 :]
with open(changelog_path, "w", encoding="utf-8") as file:
    file.write(changelog)

branch = f"automation/release-v{version}"
if "GITHUB_OUTPUT" in os.environ:
    with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as output:
        output.write("should_release=true\n")
        output.write(f"version={version}\n")
        output.write(f"branch={branch}\n")
print(f"Prepared release v{version} from {base_tag} ({len(release_commits)} release commits).")
