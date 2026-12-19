#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Check the shipped update ZIP against authenticated prior releases, without devices."""
import argparse
import hashlib
import json
from pathlib import Path
from runpy import run_path
import tempfile
from unittest.mock import patch
import os
import zipfile

from distribution import digest, json_bytes, previous_catalog, read_zip, release_catalog

ROOT = Path(__file__).resolve().parents[1]
update = run_path(str(ROOT / 'tools/update-usb.py'))['update']
PACKAGES = {
    'musha-os-v0.3.0-x64-files.zip': '5850012731f1934e9fd0ef13c07732024318c5c7b27e1dd037a3944919b513b8',
    'musha-os-0.4.0-x64.zip': '8fe486ffe8e8752823d7d4d242d771c6bf1b6c83a117add930892fb2b9277103',
}


def snapshot(root):
    return {p.relative_to(root).as_posix(): digest(p) for p in root.rglob('*') if p.is_file()}


def exercise(old, candidate, root, backup):
    meta, files = read_zip(old, allow_legacy=True)
    if meta['layout_version'] == 1:
        with zipfile.ZipFile(old) as archive:
            files['update-manifest.json'] = archive.read('update-manifest.json')
        files['musha-install.json'] = json_bytes(dict(layout_version=1, version=meta['version'],
                                                      commit=meta['commit']))
    user = {'AUTORUN.ELF': b'user app', 'SETTINGS/CONFIG.TXT': b'log=ready\n',
            'SETTINGS/PAIRING.DAT': b'private', 'DOCS/USER.TXT': b'user notes'}
    for name, data in {**files, **user}.items():
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    before = snapshot(root)
    assert update(candidate, root, backup)['changed']
    assert before == snapshot(root) and not backup.exists()
    efi = root / 'EFI/BOOT/BOOTX64.EFI'
    saved = efi.read_bytes()
    efi.write_bytes(saved + b'changed')
    try:
        update(candidate, root, backup, apply=True)
    except ValueError as exc:
        assert 'unknown managed file: EFI/BOOT/BOOTX64.EFI' in str(exc)
    else:
        raise AssertionError('Modified EFI accepted')
    efi.write_bytes(saved)
    assert before == snapshot(root) and not backup.exists()

    # Interrupt the second replacement after one verified file, then retry.
    replace = os.replace
    calls = 0

    def interrupt(src, dst):
        nonlocal calls
        calls += 1
        if calls == 2:
            raise OSError('simulated interruption')
        replace(src, dst)

    with patch('os.replace', interrupt):
        try:
            update(candidate, root, backup, apply=True)
        except OSError as exc:
            assert str(exc) == 'simulated interruption'
        else:
            raise AssertionError('Interruption not exercised')
    report = json.loads((backup / 'update-result.json').read_text())
    assert calls == 2 and len(report['completed']) == 1 and not report['applied']
    assert report['error'] == 'simulated interruption'
    for name in report['changed'] + report['removed']:
        if name in before:
            assert digest(backup / name) == before[name]
    assert not list(root.rglob('.musha-update-*'))
    retry = backup.with_name('retry')
    assert update(candidate, root, retry, apply=True)['applied']
    _, target = read_zip(candidate)
    assert snapshot(root) == {name: hashlib.sha256(data).hexdigest()
                              for name, data in {**target, **user}.items()}
    plan = update(candidate, root, retry, apply=True)
    assert not plan['changed'] and not plan['removed'] and not plan['applied']
    print('PASS migration, interruption, preservation, repeat:', meta['version'])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('history', type=Path)
    parser.add_argument('candidate', type=Path)
    args = parser.parse_args()
    packages = [args.history / name for name in PACKAGES]
    for package in packages:
        if digest(package) != PACKAGES[package.name]:
            raise ValueError('Unexpected release bytes: ' + package.name)
    meta, _ = read_zip(args.candidate)
    assert meta['version'] == (ROOT / 'VERSION').read_text().strip()
    assert previous_catalog(packages) == release_catalog() == meta['previous_hashes']
    for package in packages:
        with tempfile.TemporaryDirectory() as tmp:
            # macOS TMPDIR may traverse /var -> /private/var. Resolve only our fixture.
            base = Path(tmp).resolve(strict=True)
            exercise(package, args.candidate, base / 'drive', base / 'backup')


if __name__ == '__main__':
    main()
