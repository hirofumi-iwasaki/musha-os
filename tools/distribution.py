# SPDX-License-Identifier: Apache-2.0
"""Shared distribution contract. No device or publication operations."""
import hashlib
import json
import re
import stat
import zipfile
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parent.parent
MAX_BYTES = 64 * 1024 * 1024

def digest(path):
    h = hashlib.sha256()
    with Path(path).open('rb') as f:
        for b in iter(lambda: f.read(1024 * 1024), b''): h.update(b)
    return h.hexdigest()

def version_check(version, tag=None):
    if not re.fullmatch(r'(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(?:-[a-zA-Z0-9]+(?:[.-][a-zA-Z0-9]+)*)?', version):
        raise ValueError('Invalid distribution version')
    if tag is not None and tag != 'v' + version: raise ValueError('Tag/version mismatch')

def path_check(name):
    p = PurePosixPath(name)
    if not name or p.is_absolute() or '\\' in name or (':' in name or any(ord(c)<32 for c in name)):
        raise ValueError('Unsafe path')
    if any(x in ('', '.', '..') or x.endswith((' ', '.')) for x in name.split('/')):
        raise ValueError('Unsafe path component')
    if any(x.split('.')[0].upper() in {'CON','PRN','AUX','NUL',*[f'COM{i}' for i in range(10)],*[f'LPT{i}' for i in range(10)]} for x in p.parts):
        raise ValueError('Reserved filename')
    return p

def json_bytes(value):
    return (json.dumps(value, ensure_ascii=True, indent=2, sort_keys=True)+'\n').encode()

# SHA-256 of each member of the published v0.3.0 x64 files ZIP.
PREVIOUS = {
    "DIAGNOSE.TXT": "a2f14cfbcd82129dc58b511e8929f478efa397a9f4423d890777c38de25c0326",
    "EFI/BOOT/BOOTX64.EFI": "ba23cabb988af8349924b78914000d030899ac3589568ce8b79fa7e3bcf21cad",
    "LICENSE": "cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30",
    "NOTICE": "ab08ea64992b7e2149501b6da541d0a361e70aace64e5085a1ebaf79b1b3bb50",
    "README.TXT": "c4cb7635588990293627b374924eec5e28b13f462e4e0291ea291b9f85e0f95d",
    "third_party/freebsd-apple-bce/COPYING": "e6e12b94be39f858610a5f96df09ad4925d19b8ddee9d82bed70f475e59bbb2a",
    "third_party/freebsd-apple-bce/UPSTREAM": "daed2de310e24286c70f1cd22fc5a2b089a029b6ef5ce21efc4819257ae56fb1",
    "third_party/freebsd-e1000/COPYING": "19fb3f9f0546ad11e115c5bf9c3de4fad7d5f7386db2a5876073d8662ab610e1",
    "third_party/freebsd-e1000/UPSTREAM": "da9b820fbdb9a469f425cfc69c590bc6763da5fffceea96d9b1667e002027937",
    "third_party/lwip/COPYING": "ef4aac92e05e87cd1cdc140870ed52206ba03d4a7fe46c1e11d7ffa6c87d252b",
    "third_party/lwip/UPSTREAM": "b8d20658125e6ea073579f54279617d62d57eef31057609d4b4a5d5c05da5b30",
    "third_party/r-efi/AUTHORS": "ff92bed461f50338dd703a9ba9aee496a425957873df1d91192776e4bdf5dda7",
    "third_party/r-efi/UPSTREAM": "a42d4ac4569fb0c14fc804728f7f6e28c94e04302dbd28954a87319f2a64c08b",
    "update-manifest.json": "1d372b1cb715e6becc6aae9da6b6d409500c34fdb2325ddadcd5eb177c37580f"
}
# v0.3.0 update-usb.py also generated this local receipt.
PREVIOUS['musha-install.json'] = hashlib.sha256(json_bytes({
    'layout_version':1, 'version':'0.3.0', 'commit':'04a470ace39663175333856d75b686fbf32aeeab'
})).hexdigest()
EFI = 'EFI/BOOT/BOOTX64.EFI'
RETIRED = sorted(set(PREVIOUS) - {EFI, 'README.TXT'})
DOCS = {'DOCS/'+n:n for n in RETIRED if n in ('LICENSE','NOTICE') or n.startswith('third_party/')}
def documents():
    return {name:(ROOT/src).read_bytes() for name,src in DOCS.items()}

def make_zip(output, payload, version, provenance):
    version_check(version, provenance.get('tag'))
    retiring = 'DIAGNOSE.TXT' in payload
    manifest = {'schema':2 if retiring else 1, **({'retired_files':['MUSHA.TXT']} if retiring else {}), 'layout_version':1, 'version':version,
                'commit':provenance['commit'], 'tag':provenance.get('tag'),
                'files':{k:{'bytes':len(v),'sha256':hashlib.sha256(v).hexdigest()} for k,v in payload.items()}}
    if version == '0.4.0' or 'DOCS/LICENSE' in payload:
        if set(payload) != {EFI, 'README.TXT', *DOCS} or payload['README.TXT'] != usb_readme(version):
            raise ValueError('Unexpected USB layout or README')
        manifest.update(schema=3, layout_version=2, previous=PREVIOUS, retired_files=RETIRED)
    with zipfile.ZipFile(output, 'x', zipfile.ZIP_DEFLATED) as z:
        for name,data in sorted(dict(payload, **{'update-manifest.json':json_bytes(manifest)}).items()):
            path_check(name)
            i=zipfile.ZipInfo(name,(1980,1,1,0,0,0)); i.compress_type=zipfile.ZIP_DEFLATED; i.external_attr=0o100644 << 16
            z.writestr(i,data)
    return manifest

def read_zip(path):
    with zipfile.ZipFile(path) as z:
        seen=set(); total=0; payload={}
        if len(z.infolist()) > 512: raise ValueError('Too many ZIP entries')
        for i in z.infolist():
            path_check(i.filename)
            key=i.filename.casefold()
            if key in seen or stat.S_IFMT(i.external_attr >> 16) not in (0,stat.S_IFREG):
                raise ValueError('Duplicate, directory or symlink ZIP entry')
            seen.add(key); total+=i.file_size
            if total > MAX_BYTES: raise ValueError('ZIP payload too large')
            payload[i.filename]=z.read(i)
    m=json.loads(payload.pop('update-manifest.json'))
    version_check(m['version'], m.get('tag'))
    if m['version']=='0.4.0' and m['schema']!=3: raise ValueError('Expected schema 3')
    if m['schema']==3:
        if (m['layout_version']!=2 or m.get('previous')!=PREVIOUS or m.get('retired_files')!=RETIRED
                or set(payload)!={EFI,'README.TXT',*DOCS} or payload['README.TXT']!=usb_readme(m['version'])):
            raise ValueError('Invalid migration contract')
    elif m['schema'] not in (1,2) or m['layout_version']!=1: raise ValueError('Incompatible layout')
    retired = m.get('retired_files', [])
    if (m['schema']==1 and retired) or (m['schema']==2 and retired != ['MUSHA.TXT']):
        raise ValueError('Invalid retired managed files')
    if any(n.casefold() in {p.casefold() for p in payload} for n in retired):
        raise ValueError('Retired file is also payload')
    if m['schema']==2 and retired and 'DIAGNOSE.TXT' not in payload:
        raise ValueError('Replacement marker required')
    if set(payload)!=set(m['files']) or 'EFI/BOOT/BOOTX64.EFI' not in payload or any(n.casefold() in {'musha-install.json','update-result.json'} for n in payload): raise ValueError('Manifest contents mismatch')
    for name,b in payload.items():
        entry=m['files'][name]
        if entry!={'bytes':len(b),'sha256':hashlib.sha256(b).hexdigest()}: raise ValueError('Payload mismatch')
    # A file must not also be a parent directory, including FAT case aliases.
    for name in seen:
        if any('/'.join(name.split('/')[:i]) in seen for i in range(1,len(name.split('/')))):
            raise ValueError('Conflicting paths')
    return m,payload


def current_readme():
    return usb_readme((ROOT/'VERSION').read_text().strip())

def usb_readme(version):
    """Owner-approved removable-media help: ASCII, CRLF, bounded lines."""
    version_check(version)
    text = f"""Musha-OS {version} - developer preview
=======================================

This USB drive boots Musha-OS, a small bare-metal runtime for x86-64
UEFI PCs. It runs one external program at Ring 3, or a read-only file
viewer when no program is present.

Quick start
-----------
1. Build the C sample with the SDK (musha-os-v{version}-x64-c-sdk.zip).
2. Copy the resulting ELF to the root of this drive as AUTORUN.ELF.
3. Boot this drive through UEFI (Secure Boot off). The program's
   output appears on screen, followed by its exit status.
4. Without AUTORUN.ELF, the file viewer starts. An external USB
   keyboard is required for the viewer.
5. Select an ELF and press Enter to run it. After exit, select
   another program. Automatic launch occurs only once per boot.

Files on this drive
-------------------
EFI/BOOT/BOOTX64.EFI  Musha-OS itself (do not rename)
AUTORUN.ELF           Your program (optional, you add it)
DOCS/                 License, notices and third-party license texts
README.TXT            Startup verification file (keep unchanged)

Documentation:
https://github.com/hirofumi-iwasaki/musha-os/blob/main/docs/sdk-guide.md
Source and updates:
https://github.com/hirofumi-iwasaki/musha-os

The application ABI is experimental and may change between versions.
Musha-OS never writes to this drive.
"""
    data = text.replace('\n', '\r\n').encode('ascii')
    if len(data) >= 4096 or any(len(line) > 72 for line in data.splitlines()):
        raise ValueError('USB README exceeds display limits')
    return data
