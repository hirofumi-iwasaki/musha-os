// Copyright 2026 Hirofumi Iwasaki
// SPDX-License-Identifier: Apache-2.0
use super::*;
fn put16(b: &mut [u8], n: usize, v: u16) {
    b[n..n + 2].copy_from_slice(&v.to_le_bytes());
}
fn put32(b: &mut [u8], n: usize, v: u32) {
    b[n..n + 4].copy_from_slice(&v.to_le_bytes());
}
struct Disk {
    start: u64,
    size: usize,
    root_cycle: bool,
    file_cycle: bool,
    short: bool,
    active: u16,
    bad_bpb: bool,
}
impl Disk {
    fn new(size: usize, start: u64) -> Self {
        Self {
            start,
            size,
            root_cycle: false,
            file_cycle: false,
            short: false,
            active: 0,
            bad_bpb: false,
        }
    }
    fn fatsecs(&self) -> u64 {
        (65527 * 4u64).div_ceil(self.size as u64)
    }
    fn data(&self) -> u64 {
        32 + 2 * self.fatsecs()
    }
    fn total(&self) -> u64 {
        self.data() + 65525
    }
    fn read(&self, lba: u64, b: &mut [u8]) -> Result<(), Error> {
        assert_eq!(b.len(), self.size);
        assert!(lba < self.start + self.total());
        b.fill(0);
        if lba == 0 && self.start != 0 {
            b[0] = 0xeb; // MBR bootstrap can also begin with a jump.
            b[510..512].copy_from_slice(&[0x55, 0xaa]);
            b[450] = 12;
            put32(b, 454, self.start as u32);
            put32(b, 458, self.total() as u32);
            return Ok(());
        }
        let Some(relative) = lba.checked_sub(self.start) else {
            return Ok(());
        };
        if relative == 0 {
            b[0] = 0xeb;
            put16(b, 11, self.size as u16);
            b[13] = if self.bad_bpb { 3 } else { 1 };
            put16(b, 14, 32);
            b[16] = 2;
            put32(b, 32, self.total() as u32);
            put32(b, 36, self.fatsecs() as u32);
            put16(b, 40, self.active);
            put32(b, 44, 2);
            b[510..512].copy_from_slice(&[0x55, 0xaa]);
        } else if relative == 32 || relative == 32 + self.fatsecs() {
            for (cluster, next) in [
                (2, if self.root_cycle { 2 } else { 4 }),
                (4, 0x0fffffff),
                (
                    3,
                    if self.file_cycle {
                        3
                    } else if self.short {
                        0x0fffffff
                    } else {
                        5
                    },
                ),
                (5, 7),
                (7, 0x0fffffff),
            ] {
                put32(b, cluster * 4, next);
            }
        } else if relative == self.data() {
            for e in b.chunks_exact_mut(32) {
                e[0] = 0xe5;
            }
        } else if relative == self.data() + 2 {
            b[..11].copy_from_slice(b"DIAGNOSETXT");
            b[11] = 32;
            put16(b, 26, 3);
            put32(b, 28, if self.size == 4096 { 9000 } else { 1200 });
        } else if let Some(index) = [self.data() + 1, self.data() + 3, self.data() + 5]
            .iter()
            .position(|v| *v == relative)
        {
            for (i, v) in b.iter_mut().enumerate() {
                *v = ((index * self.size + i) * 17) as u8;
            }
        }
        Ok(())
    }
}
#[test]
fn fragmented_file_and_directory_mbr_and_superfloppy() {
    for start in [0, 2048] {
        let disk = Disk::new(512, start);
        let mut out = [0u8; 1200];
        assert_eq!(
            read_root(
                disk.start + disk.total(),
                512,
                b"DIAGNOSETXT",
                &mut out,
                &mut |l, b| disk.read(l, b)
            ),
            Ok(1200)
        );
        for (i, b) in out.iter().enumerate() {
            assert_eq!(*b, (i * 17) as u8);
        }
    }
}
#[test]
fn cycles_short_chain_and_small_buffer() {
    for kind in 0..3 {
        let mut disk = Disk::new(512, 0);
        disk.root_cycle = kind == 0;
        disk.file_cycle = kind == 1;
        disk.short = kind == 2;
        let mut out = [0u8; 1200];
        assert_eq!(
            read_root(disk.total(), 512, b"DIAGNOSETXT", &mut out, &mut |l, b| {
                disk.read(l, b)
            }),
            Err(Error::Corrupt)
        );
    }
    let disk = Disk::new(512, 0);
    assert_eq!(
        read_root(
            disk.total(),
            512,
            b"DIAGNOSETXT",
            &mut [0u8; 10],
            &mut |l, b| disk.read(l, b)
        ),
        Err(Error::TooLarge)
    );
}
#[test]
fn geometry_partition_limits_and_active_fat() {
    let mut disk = Disk::new(512, 2048);
    let blocks = disk.start + disk.total();
    disk.bad_bpb = true;
    assert_eq!(
        read_root(
            blocks,
            512,
            b"DIAGNOSETXT",
            &mut [0u8; 1200],
            &mut |l, b| disk.read(l, b)
        ),
        Err(Error::Corrupt)
    );
    disk.bad_bpb = false;
    disk.active = 0x81;
    assert_eq!(
        read_root(
            blocks,
            512,
            b"DIAGNOSETXT",
            &mut [0u8; 1200],
            &mut |l, b| disk.read(l, b)
        ),
        Ok(1200)
    );
    disk.active = 0x82;
    assert_eq!(
        read_root(
            blocks,
            512,
            b"DIAGNOSETXT",
            &mut [0u8; 1200],
            &mut |l, b| disk.read(l, b)
        ),
        Err(Error::Corrupt)
    );
    disk.active = 0;
    assert_eq!(
        read_root(
            blocks - 1,
            512,
            b"DIAGNOSETXT",
            &mut [0u8; 1200],
            &mut |l, b| disk.read(l, b)
        ),
        Err(Error::Corrupt)
    );
}
#[test]
fn missing_file_and_io_failure() {
    let disk = Disk::new(512, 0);
    assert_eq!(
        read_root(
            disk.total(),
            512,
            b"ABSENT  TXT",
            &mut [0u8; 1200],
            &mut |l, b| disk.read(l, b)
        ),
        Err(Error::NotFound)
    );
    assert_eq!(
        read_root(
            disk.total(),
            512,
            b"DIAGNOSETXT",
            &mut [0u8; 1200],
            &mut |_, _| Err(Error::Io)
        ),
        Err(Error::Io)
    );
}

#[test]
fn sectors_4096_and_large_fragmented_file() {
    let disk = Disk::new(4096, 0);
    let mut out = [0u8; 9000];
    assert_eq!(
        read_root(disk.total(), 4096, b"DIAGNOSETXT", &mut out, &mut |l, b| {
            disk.read(l, b)
        }),
        Ok(9000)
    );
    for (i, b) in out.iter().enumerate() {
        assert_eq!(*b, (i * 17) as u8);
    }
}

fn put64(b: &mut [u8], n: usize, v: u64) {
    b[n..n + 8].copy_from_slice(&v.to_le_bytes());
}
// Independent test CRC implementation, also checked against a published vector.
fn crc32(b: &[u8]) -> u32 {
    let mut crc = 0xffffffff;
    for &v in b {
        crc ^= v as u32;
        for _ in 0..8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ 0xedb88320;
            } else {
                crc >>= 1;
            }
        }
    }
    !crc
}
struct GptDisk {
    disk: Disk,
    blocks: u64,
    primary: [u8; 4096],
    backup: [u8; 4096],
    array: [u8; 16384],
    hybrid: bool,
    bad_backup_array: bool,
}
impl GptDisk {
    fn new(size: usize) -> Self {
        let disk = Disk::new(size, 2048);
        let blocks = disk.start + disk.total() + 16384 / size as u64 + 1;
        let mut result = Self {
            disk,
            blocks,
            primary: [0; 4096],
            backup: [0; 4096],
            array: [0; 16384],
            hybrid: false,
            bad_backup_array: false,
        };
        result.array[..16].copy_from_slice(&[
            0x28, 0x73, 0x2a, 0xc1, 0x1f, 0xf8, 0xd2, 0x11, 0xba, 0x4b, 0, 0xa0, 0xc9, 0x3e, 0xc9,
            0x3b,
        ]);
        result.array[16] = 2;
        put64(&mut result.array, 32, 2048);
        put64(&mut result.array, 40, 2048 + result.disk.total() - 1);
        let array_sectors = 16384 / size as u64;
        for (b, mine, other, array) in [
            (&mut result.primary, 1, blocks - 1, 2),
            (
                &mut result.backup,
                blocks - 1,
                1,
                blocks - 1 - array_sectors,
            ),
        ] {
            b[..8].copy_from_slice(b"EFI PART");
            put32(b, 8, 0x10000);
            put32(b, 12, 92);
            put64(b, 24, mine);
            put64(b, 32, other);
            put64(b, 40, 2 + array_sectors);
            put64(b, 48, blocks - array_sectors - 2);
            b[56] = 1;
            put64(b, 72, array);
            put32(b, 80, 128);
            put32(b, 84, 128);
        }
        result.checksums();
        result
    }
    fn checksums(&mut self) {
        let crc = crc32(&self.array);
        for b in [&mut self.primary, &mut self.backup] {
            put32(b, 88, crc);
            put32(b, 16, 0);
            let value = crc32(&b[..92]);
            put32(b, 16, value);
        }
    }
    fn read(&self, lba: u64, b: &mut [u8]) -> Result<(), Error> {
        assert!(lba < self.blocks);
        let n = b.len();
        if lba == 0 {
            b.fill(0);
            b[510..512].copy_from_slice(&[0x55, 0xaa]);
            b[450] = 0xee;
            put32(b, 454, 1);
            put32(b, 458, (self.blocks - 1) as u32);
            if self.hybrid {
                b[466] = 12;
            }
        } else if lba == 1 {
            b.copy_from_slice(&self.primary[..n]);
        } else if lba == self.blocks - 1 {
            b.copy_from_slice(&self.backup[..n]);
        } else if (2..2 + 16384 / n as u64).contains(&lba) {
            let offset = (lba - 2) as usize * n;
            b.copy_from_slice(&self.array[offset..offset + n]);
        } else if (self.blocks - 1 - 16384 / n as u64..self.blocks - 1).contains(&lba) {
            let offset = (lba - (self.blocks - 1 - 16384 / n as u64)) as usize * n;
            b.copy_from_slice(&self.array[offset..offset + n]);
            if self.bad_backup_array {
                b[0] ^= 1;
            }
        } else {
            self.disk.read(lba, b)?;
        }
        Ok(())
    }
    fn file(&self) -> Result<usize, Error> {
        let mut out = [0; 9000];
        read_root(
            self.blocks,
            self.disk.size,
            b"DIAGNOSETXT",
            &mut out,
            &mut |l, b| self.read(l, b),
        )
    }
}
#[test]
fn gpt_primary_backup_512_and_4096() {
    assert_eq!(crc32(b"123456789"), 0xcbf43926);
    for size in [512, 4096] {
        let disk = GptDisk::new(size);
        assert_eq!(disk.file(), Ok(if size == 512 { 1200 } else { 9000 }));
        let fs = fat32::FileSystem::discover(disk.blocks, size, |l, b| disk.read(l, b)).unwrap();
        assert_eq!(fs.entries()[0].name(), b"DIAGNOSETXT");
    }
}
#[test]
fn gpt_single_basic_data_512_and_4096() {
    for size in [512, 4096] {
        let mut disk = GptDisk::new(size);
        disk.array[..16].copy_from_slice(&gpt::BASIC_DATA);
        disk.checksums();
        assert_eq!(disk.file(), Ok(if size == 512 { 1200 } else { 9000 }));
        let fs = fat32::FileSystem::discover(disk.blocks, size, |l, b| disk.read(l, b)).unwrap();
        assert_eq!(fs.entries()[0].name(), b"DIAGNOSETXT");
    }
}
#[test]
fn gpt_multiple_boot_candidates_rejected_before_bpb() {
    for size in [512, 4096] {
        for basic_first in [false, true] {
            let mut disk = GptDisk::new(size);
            if basic_first {
                disk.array[..16].copy_from_slice(&gpt::BASIC_DATA);
            }
            disk.array[128..144].copy_from_slice(&gpt::BASIC_DATA);
            disk.array[144] = 3;
            put64(&mut disk.array, 160, 100);
            put64(&mut disk.array, 168, 199);
            disk.checksums();
            assert_eq!(disk.file(), Err(Error::Unsupported));
            assert!(matches!(
                fat32::FileSystem::discover(disk.blocks, size, |l, b| disk.read(l, b)),
                Err(Error::Unsupported)
            ));
        }
    }
}

#[test]
fn gpt_rejects_crc_corruption_and_hybrid_mbr() {
    for kind in 0..5 {
        let mut disk = GptDisk::new(512);
        match kind {
            0 => disk.primary[56] ^= 1,
            1 => disk.backup[56] ^= 1,
            2 => disk.array[60] ^= 1,
            3 => disk.bad_backup_array = true,
            _ => disk.hybrid = true,
        }
        assert_eq!(disk.file(), Err(Error::Corrupt), "case {kind}");
    }
}
#[test]
fn gpt_rejects_ranges_duplicates_overlap_and_header_mismatch() {
    for kind in 0..10 {
        let mut disk = GptDisk::new(512);
        match kind {
            0 => put64(&mut disk.array, 32, 1),
            1 => put64(&mut disk.array, 40, u64::MAX),
            2 => put64(&mut disk.array, 32, 2048 + disk.disk.total()),
            3 => disk.array[16..32].fill(0),
            4 | 5 => {
                disk.array[128] = 1;
                disk.array[144] = if kind == 4 { 2 } else { 3 };
                put64(&mut disk.array, 160, 2048);
                put64(&mut disk.array, 168, 2049);
            }
            6 => put64(&mut disk.primary, 72, u64::MAX),
            7 => put64(&mut disk.backup, 32, 2),
            8 => disk.backup[56] = 3,
            _ => put64(&mut disk.primary, 40, u64::MAX),
        }
        disk.checksums();
        assert_eq!(disk.file(), Err(Error::Corrupt), "case {kind}");
    }
}
#[test]
fn gpt_bounded_format_and_missing_esp() {
    let mut disk = GptDisk::new(512);
    put32(&mut disk.primary, 80, u32::MAX);
    disk.checksums();
    assert_eq!(disk.file(), Err(Error::Unsupported));
    let mut disk = GptDisk::new(512);
    disk.array[0] = 1;
    disk.checksums();
    assert_eq!(disk.file(), Err(Error::Unsupported));
}

#[test]
fn fat32_catalog_atomic_chunks_and_bounds() {
    for size in [512, 4096] {
        for start in [0, 2048] {
            let disk = Disk::new(size, start);
            let mut fs = fat32::FileSystem::mount(
                start + disk.total(),
                size,
                start,
                disk.total(),
                |l, b| disk.read(l, b),
            )
            .unwrap();
            assert_eq!(fs.entries().len(), 1);
            assert_eq!(fs.entries()[0].name(), b"DIAGNOSETXT");
            let length = fs.entries()[0].len() as usize;
            for chunk in [1, 7, 511, 512, 513, 4096] {
                let mut offset = 0;
                while offset < length {
                    let mut out = [0xa5; 4096];
                    let n = fs.read_at(0, offset as u64, &mut out[..chunk]).unwrap();
                    for (i, &v) in out[..n].iter().enumerate() {
                        assert_eq!(v, ((offset + i) * 17) as u8);
                    }
                    assert!(out[n..].iter().all(|&v| v == 0xa5));
                    offset += n;
                }
                assert_eq!(fs.read_at(0, offset as u64, &mut [0; 1]), Ok(0));
            }
            assert_eq!(fs.read_at(0, u64::MAX, &mut [0; 1]), Ok(0));
            assert_eq!(fs.read_at(1, 0, &mut [0; 1]), Err(Error::NotFound));
            assert_eq!(fs.read_at(0, 0, &mut [0; 4097]), Err(Error::TooLarge));
        }
    }
}
#[test]
fn fat32_stream_chain_errors_and_io_preserve_buffer() {
    for kind in 0..4 {
        let mut disk = Disk::new(512, 0);
        disk.file_cycle = kind == 0;
        disk.short = kind == 1;
        let mut fs = fat32::FileSystem::mount(disk.total(), 512, 0, disk.total(), |l, b| {
            disk.read(l, b)?;
            if kind == 2 && l == disk.data() + 3 {
                return Err(Error::Io);
            }
            if kind == 3 && l == 32 {
                put32(b, 7 * 4, 3);
            }
            Ok(())
        })
        .unwrap();
        let mut out = [0xa5; 1200];
        assert_eq!(
            fs.read_at(0, 0, &mut out),
            Err(if kind == 2 { Error::Io } else { Error::Corrupt })
        );
        assert_eq!(out, [0xa5; 1200]);
    }
    let mut disk = Disk::new(512, 0);
    disk.root_cycle = true;
    assert!(matches!(
        fat32::FileSystem::mount(disk.total(), 512, 0, disk.total(), |l, b| disk.read(l, b)),
        Err(Error::Corrupt)
    ));
}
#[test]
fn fat32_catalog_through_common_request_api() {
    use musha_api::stream::{Entry, Error as ApiError, Files, Format};
    let disk = Disk::new(512, 0);
    let fs = fat32::FileSystem::mount(disk.total(), 512, 0, disk.total(), |l, b| disk.read(l, b))
        .unwrap();
    let mut name = [0; 255];
    for (to, from) in name.iter_mut().zip(b"DIAGNOSE.TXT") {
        *to = *from as u16;
    }
    let entries = [Entry {
        name,
        name_len: 12,
        bytes: fs.entries()[0].len(),
    }];
    let sources = [fs.source(0).unwrap()];
    drop(fs);
    let mut service = Files::new();
    service.mount(Format::Fat32, &entries).unwrap();
    let id = service
        .list_next(&mut service.list_begin().unwrap())
        .unwrap()
        .unwrap()
        .0;
    let handle = service.open_id(id).unwrap();
    let mut position = 0;
    loop {
        let mut out = [0xa5; 7];
        match service.read(handle, &mut out) {
            Err(ApiError::Again) => {
                let request = service.take_request().unwrap();
                let mut owned = [0; 4096];
                let mut operation = crate::operation::Read::new(
                    sources[request.index()]
                        .begin_plan(request.offset(), request.length())
                        .unwrap(),
                );
                loop {
                    match operation.poll().unwrap() {
                        crate::operation::Progress::Yield => {}
                        crate::operation::Progress::Read(r) => {
                            assert_eq!(operation.poll(), Ok(crate::operation::Progress::Pending));
                            assert_eq!(operation.finish(&mut owned), Ok(None));
                            let mut sector = [0; 4096];
                            disk.read(r.lba(), &mut sector[..r.bytes()]).unwrap();
                            assert!(operation.complete(r, Ok(&sector[..r.bytes()])));
                        }
                        crate::operation::Progress::Complete => break,
                        _ => panic!(),
                    }
                }
                let n = operation.finish(&mut owned).unwrap().unwrap();
                assert!(service.complete(request, Ok(&owned[..n])));
            }
            Ok(0) => break,
            Ok(n) => {
                for &byte in &out[..n] {
                    assert_eq!(byte, (position * 17) as u8);
                    position += 1;
                }
            }
            other => panic!("{other:?}"),
        }
    }
    assert_eq!(position, 1200);
    service.close(handle).unwrap();
}

#[test]
fn fat32_catalog_empty_oversize_duplicate_and_limits() {
    let disk = Disk::new(512, 0);
    for kind in 0..4 {
        let mounted = fat32::FileSystem::mount(disk.total(), 512, 0, disk.total(), |l, b| {
            disk.read(l, b)?;
            if l == disk.data() + 2 {
                match kind {
                    0 => {
                        put16(b, 26, 0);
                        put32(b, 28, 0);
                    }
                    1 => put32(b, 28, 64 * 1024 * 1024 + 1),
                    2 => {
                        let first: [u8; 32] = b[..32].try_into().unwrap();
                        b[32..64].copy_from_slice(&first);
                    }
                    _ => put16(b, 20, 0xf000),
                }
            }
            Ok(())
        });
        if kind >= 2 {
            assert!(matches!(
                mounted,
                Err(Error::Corrupt | Error::DuplicateName(_))
            ));
        } else {
            let mut fs = mounted.unwrap();
            let mut out = [0xa5; 1];
            assert_eq!(
                fs.read_at(0, 0, &mut out),
                if kind == 0 {
                    Ok(0)
                } else {
                    Err(Error::TooLarge)
                }
            );
            assert_eq!(out, [0xa5]);
        }
    }
    assert!(matches!(
        fat32::FileSystem::mount(disk.total(), 512, u64::MAX, 2, |l, b| disk.read(l, b)),
        Err(Error::Corrupt)
    ));
}

#[test]
fn discovered_catalog_uses_validated_partition_selection() {
    for size in [512, 4096] {
        for start in [0, 2048] {
            let disk = Disk::new(size, start);
            let fs =
                fat32::FileSystem::discover(start + disk.total(), size, |l, b| disk.read(l, b))
                    .unwrap();
            assert_eq!(fs.entries()[0].name(), b"DIAGNOSETXT");
        }
    }
}
#[test]
fn operation_cancel_or_error_at_every_sector_preserves_output() {
    use crate::operation::{Progress, Read};
    let disk = Disk::new(512, 0);
    let fs = fat32::FileSystem::discover(disk.total(), 512, |l, b| disk.read(l, b)).unwrap();
    for cancel in [false, true] {
        for stop in 0..6 {
            let mut op = Read::new(fs.begin_plan(0, 0, 1200).unwrap());
            let mut sectors = 0;
            let mut out = [0xa5; 1200];
            let mut old = None;
            for turn in 0..100 {
                assert!(turn < 99);
                match op.poll().unwrap() {
                    Progress::Yield => {}
                    Progress::Read(r) => {
                        assert_eq!(op.poll(), Ok(Progress::Pending));
                        assert_eq!(op.finish(&mut out), Ok(None));
                        if let Some(previous) = old {
                            assert!(!op.complete(previous, Err(Error::Io)));
                        }
                        if sectors == stop {
                            if cancel {
                                op.cancel();
                                assert!(!op.is_quiescent());
                                assert_eq!(op.poll(), Err(Error::Io));
                            }
                            assert!(op.complete(r, Err(Error::Io)));
                            assert!(op.is_quiescent());
                            assert!(!op.complete(r, Err(Error::Io)));
                            assert_eq!(op.poll(), Err(Error::Io));
                            assert_eq!(op.finish(&mut out), Err(Error::Io));
                            assert!(out.iter().all(|&b| b == 0xa5));
                            break;
                        }
                        let mut b = [0; 512];
                        disk.read(r.lba(), &mut b).unwrap();
                        assert!(op.complete(r, Ok(&b)));
                        old = Some(r);
                        sectors += 1;
                    }
                    _ => panic!("fault point was not reached"),
                }
            }
        }
    }
    assert!(core::mem::size_of::<Read>() < 12288);
}

#[test]
fn fat32_claimed_extent_cannot_cross_physical_end() {
    for size in [512, 4096] {
        let disk = Disk::new(size, 0);
        let limit = disk.total() - 1;
        let mut output = [0xa5; 1200];
        let result = read_root(limit, size, b"DIAGNOSETXT", &mut output, &mut |l, b| {
            assert!(l < limit);
            disk.read(l, b)
        });
        assert!(result.is_err());
        assert_eq!(output, [0xa5; 1200]);
    }
}
