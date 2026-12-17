#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Mutate independent copies of the 64 MiB diagnostic FAT32 image only."""
import argparse
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import tempfile
from distribution import current_readme

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--firmware-dir', required=True)
parser.add_argument('--usb-image', type=Path, required=True)
args = parser.parse_args()
expected = current_readme()
for case in ('missing', 'short', 'modified'):
    with tempfile.TemporaryDirectory() as tmp:
        image = Path(tmp)/'test.img'
        shutil.copyfile(args.usb_image, image)
        with image.open('r+b') as f:
            f.seek(2048*512)
            boot = f.read(512)
            assert boot[13] == 1
            root = (2048+32+2*struct.unpack_from('<I', boot, 36)[0])*512
            f.seek(root)
            directory = f.read(512)
            pos = next(i for i in range(0,512,32) if directory[i:i+11]==b'README  TXT')
            cluster = struct.unpack_from('<H', directory, pos+26)[0]
            offset = root+(cluster-2)*512
            f.seek(offset)
            assert f.read(len(expected)) == expected
            if case == 'missing':
                f.seek(root+pos)
                f.write(b'\xe5')
            elif case == 'short':
                f.seek(root+pos+28)
                f.write(struct.pack('<I',len(expected)-1))
            else:
                f.seek(offset+512)
                f.write(bytes([expected[512]^1]))
        subprocess.run([sys.executable, Path(__file__).with_name('smoke-qemu.py'),
                        '--firmware-dir', args.firmware_dir, '--usb-image', image,
                        '--bad-readme', case, '--output', 'out/readme-'+case], check=True)
        print('PASS README rejection',case,flush=True)
