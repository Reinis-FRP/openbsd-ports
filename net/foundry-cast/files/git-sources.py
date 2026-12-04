"""Make the lockfile's Git sources available to frozen Cargo using distfile trees."""

import json
import sys
import tomllib
from collections import defaultdict
from pathlib import Path
from urllib.parse import parse_qsl, urlsplit

workspace = Path(sys.argv[1])
workdir = workspace.parent
sources = defaultdict(set)
with (workspace / "Cargo.lock").open("rb") as lockfile:
    for package in tomllib.load(lockfile)["package"]:
        source = package.get("source", "")
        if source.startswith("git+"):
            sources[source].add(package["name"])

with (workdir / ".cargo/config.toml").open("a") as config:
    for source, packages in sorted(sources.items()):
        url = urlsplit(source.removeprefix("git+"))
        project = Path(url.path).stem
        checkout = workspace / "git" / f"{project}-{url.fragment}"
        # The Optimism repository keeps its Rust workspace below rust/.
        root = checkout / "rust" if project == "optimism" else checkout
        directory = root / ".port-vendor"
        directory.mkdir(exist_ok=True)
        for manifest in checkout.rglob("Cargo.toml"):
            with manifest.open("rb") as stream:
                doc = tomllib.load(stream)
            name = doc.get("package", {}).get("name")
            if name not in packages:
                continue
            packages.remove(name)
            if "workspace" not in doc and "workspace" not in doc["package"]:
                # Cargo reads this manifest through the directory-source symlink.
                # Resolve inherited fields against its original workspace.
                original = manifest.read_text()
                # Keep the local workspace path out of make update-patches.
                backup = manifest.with_name(manifest.name + ".beforesubst")
                backup.write_text(original)
                header = f"[package]\nworkspace = {json.dumps(str(root))}"
                manifest.write_text(original.replace("[package]", header, 1))
            (manifest.parent / ".cargo-checksum.json").write_text('{"files":{},"package":null}')
            link = directory / name
            if not link.exists():
                link.symlink_to(manifest.parent)
        if packages:
            raise ValueError(f"{checkout}: missing packages {sorted(packages)}")
        key = url.fragment
        config.write(f'\n[source."git-{key}"]\ngit = "{url.scheme}://{url.netloc}{url.path}"\n')
        for field, value in parse_qsl(url.query):
            config.write(f'{field} = {json.dumps(value)}\n')
        config.write(f'replace-with = "archive-{key}"\n[source."archive-{key}"]\n')
        config.write(f'directory = {json.dumps(str(directory))}\n')
