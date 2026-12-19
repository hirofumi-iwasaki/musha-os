// SPDX-License-Identifier: Apache-2.0
#![allow(dead_code, unexpected_cfgs)]
static DEBUG: std::sync::Mutex<Vec<u8>> = std::sync::Mutex::new(Vec::new());
fn debug(bytes: &[u8]) {
    DEBUG.lock().unwrap().extend_from_slice(bytes);
}
fn debug_text() -> String {
    String::from_utf8(DEBUG.lock().unwrap().clone()).unwrap()
}
mod bluetooth {
    pub fn present() -> bool {
        false
    }
}
mod cpu {
    pub fn hex(_: u64) -> [u8; 16] {
        [b'0'; 16]
    }
}
mod diagnostics {
    pub fn startup_snapshot() {}
}
mod settings {
    #[derive(Clone, Copy, Debug)]
    pub enum ReadState {
        Loaded,
        MissingDirectory,
        MissingFile,
        Malformed,
        NonFat32,
        Unavailable,
    }
    pub struct Settings {
        pub config: musha_platform::config::Config,
        pub state: ReadState,
        pub forced: bool,
    }
}
mod bootstate {
    pub fn update(f: impl FnOnce(&mut musha_platform::readiness::Report, Option<u64>)) {
        let mut r = musha_platform::readiness::Report::NEW;
        f(&mut r, None);
    }
    pub fn epoch_now() -> Option<u64> {
        Some(100)
    }
    pub fn report() -> musha_platform::readiness::Report {
        musha_platform::readiness::Report::NEW
    }
}
#[path = "../../boot/src/appconsole.rs"]
mod appconsole;
#[path = "../../boot/src/bootlog.rs"]
mod bootlog;
#[path = "../../boot/src/timing.rs"]
mod timing;
// One test owns the BSP globals for the entire matrix; no parallel API calls.
#[test]
fn five_log_levels_retained_ring_application_and_failure_boundaries() {
    use musha_platform::{
        boot_log::Level,
        config::{Config, LogLevel},
    };
    for (width, height) in [
        (320, 356),
        (640, 480),
        (1024, 768),
        (1920, 1080),
        (2048, 2048),
    ] {
        for log in [
            LogLevel::Quiet,
            LogLevel::Ready,
            LogLevel::Phases,
            LogLevel::Devices,
            LogLevel::Trace,
        ] {
            let mut pixels = vec![0x12345678u32; width * height + 16];
            let fb = musha_framebuffer::Framebuffer {
                base: pixels.as_mut_ptr() as usize,
                bytes: width * height * 4,
                width,
                height,
                stride: width,
                format: 0,
            };
            let config = Config {
                log,
                ..Config::default()
            };
            bootlog::configure(config);
            bootlog::initialize(
                fb,
                settings::Settings {
                    config,
                    state: settings::ReadState::Loaded,
                    forced: false,
                },
                false,
            );
            if matches!(log, LogLevel::Quiet | LogLevel::Ready) {
                assert!(
                    pixels.iter().all(|v| *v == 0x12345678),
                    "startup must not fill at {log:?}"
                );
            }
            pixels[..width * height].fill(0x12345678);
            bootlog::event(
                Level::Ready,
                "",
                format_args!("Musha-OS {} ready", version()),
            );
            if log == LogLevel::Quiet {
                assert!(pixels.iter().all(|v| *v == 0x12345678));
            } else {
                assert!(pixels[..width * height].iter().any(|v| *v != 0x12345678));
            }
            // Device decisions appear at Devices/Trace; low-level details only
            // at Trace. Both still enter the retained ring at every setting.
            pixels[..width * height].fill(0x12345678);
            bootlog::device("usb", format_args!("Decision README.TXT width={width}"));
            assert_eq!(
                pixels[..width * height].iter().any(|v| *v != 0x12345678),
                matches!(log, LogLevel::Devices | LogLevel::Trace)
            );
            pixels[..width * height].fill(0x12345678);
            bootlog::detail("usb", format_args!("LowLevel AUTORUN.ELF width={width}"));
            assert_eq!(
                pixels[..width * height].iter().any(|v| *v != 0x12345678),
                log == LogLevel::Trace
            );
            pixels[..width * height].fill(0x12345678);
            bootlog::summary_phase("storage", "FAT32 readable");
            assert_eq!(
                pixels[..width * height].iter().any(|v| *v != 0x12345678),
                matches!(log, LogLevel::Phases | LogLevel::Trace)
            );
            // No footer or overlay may repaint over the viewer's ownership.
            pixels[..width * height].fill(0x12345678);
            bootlog::overlay();
            assert!(pixels.iter().all(|v| *v == 0x12345678));
            bootlog::viewer(true);
            bootlog::phase("usb", "host ready");
            assert!(pixels.iter().all(|v| *v == 0x12345678));
            bootlog::viewer(false);
            pixels[..width * height].fill(0x12345678);
            bootlog::failure("clock", "missing");
            bootlog::halted();
            let changed: Vec<_> = pixels[..width * height]
                .iter()
                .copied()
                .filter(|p| *p != 0x12345678)
                .collect();
            assert!(!changed.is_empty(), "required failure hidden at {log:?}");
            assert!(
                changed.iter().all(|p| matches!(*p, 0 | 0xffffff)),
                "colored failure band returned"
            );
            assert_eq!(&pixels[width * height..], &[0x12345678; 16]);
        }
    }
    let mut pixels = vec![0x12345678u32; 640 * 480 + 16];
    let fb = musha_framebuffer::Framebuffer {
        base: pixels.as_mut_ptr() as usize,
        bytes: 640 * 480 * 4,
        width: 640,
        height: 480,
        stride: 640,
        format: 0,
    };
    let config = Config {
        log: LogLevel::Quiet,
        ..Config::default()
    };
    bootlog::configure(config);
    bootlog::initialize(
        fb,
        settings::Settings {
            config,
            state: settings::ReadState::Loaded,
            forced: false,
        },
        false,
    );
    // A repeated device decision is retained as Trace and stops repainting
    // Devices. It does not disappear from the ring.
    bootlog::configure(Config {
        log: LogLevel::Devices,
        ..config
    });
    bootlog::device_once(0xfeed, "usb", format_args!("CasePreserved README.TXT"));
    assert!(pixels[..640 * 480].iter().any(|p| *p != 0x12345678));
    pixels[..640 * 480].fill(0x12345678);
    bootlog::device_once(0xfeed, "usb", format_args!("CasePreserved README.TXT"));
    assert!(pixels.iter().all(|p| *p == 0x12345678));
    let mut levels = Vec::new();
    bootlog::test_record_levels(|level, ms| levels.push((level, ms)));
    assert_eq!(
        levels[levels.len() - 2..]
            .iter()
            .map(|r| r.0)
            .collect::<Vec<_>>(),
        [Level::Devices, Level::Trace]
    );
    bootlog::configure(Config {
        log: LogLevel::Trace,
        ..config
    });
    for _ in 0..2 {
        pixels[..640 * 480].fill(0x12345678);
        bootlog::device_once(0xbeef, "usb", format_args!("TraceBoth SanDisk"));
        assert!(pixels[..640 * 480].iter().any(|p| *p != 0x12345678));
    }
    // Fill the remaining 126 slots without painting; overflow stays Trace,
    // and cannot evict an earlier device key or suppress a retained record.
    bootlog::viewer(true);
    for key in 0..126 {
        bootlog::device_once(key, "usb", format_args!("Capacity {key}"));
    }
    bootlog::viewer(false);
    bootlog::configure(Config {
        log: LogLevel::Devices,
        ..config
    });
    pixels[..640 * 480].fill(0x12345678);
    bootlog::device_once(0xcafe, "usb", format_args!("OverflowStillRetained"));
    bootlog::device_once(0xfeed, "usb", format_args!("OriginalKeyStillTrace"));
    assert!(pixels.iter().all(|p| *p == 0x12345678));
    levels.clear();
    bootlog::test_record_levels(|level, ms| levels.push((level, ms)));
    assert_eq!(
        levels[levels.len() - 2..]
            .iter()
            .map(|r| r.0)
            .collect::<Vec<_>>(),
        [Level::Trace, Level::Trace]
    );
    bootlog::configure(config);
    appconsole::prepare(fb);
    assert!(pixels.iter().all(|p| *p == 0x12345678));
    // Quiet suppresses startup, never the application's own output or rejection.
    appconsole::append(b"application output\n");
    assert!(pixels[..640 * 480].iter().any(|p| *p != 0x12345678));
    appconsole::rejected(b"Invalid ELF or ABI NOTE");
    bootlog::ready(false);
    for i in 0..300 {
        timing::record(format_args!("stage {i}"));
    }
    bootlog::dump();
    let text = debug_text();
    assert!(text.contains(&format!("MUSHA: LOG Musha-OS {} ready\n", version())));
    assert!(text.contains("MUSHA: LOG ERROR: clock: missing\n"));
    assert!(text.contains("MUSHA: LOG Musha-OS halted\n"));
    let retained = text.rsplit_once("MUSHA: RING_BEGIN\n").unwrap().1;
    assert!(retained.contains("MUSHA: RING_END\n"));
    assert!(retained.contains("settings: CONFIG.TXT loaded"));
    assert!(retained.contains("Decision README.TXT"));
    assert!(retained.contains("LowLevel AUTORUN.ELF"));
    assert_eq!(retained.matches("CasePreserved README.TXT").count(), 2);
    assert!(retained.contains("OverflowStillRetained"));
    assert!(retained.contains("OriginalKeyStillTrace"));
    assert_eq!(retained.matches("TraceBoth SanDisk").count(), 2);
    assert!(!text.contains(&format!("musha-os {} starting", version())));
    assert!(!text.contains(&format!("musha-os {} ready", version())));
    assert!(retained.contains("application output\n"));
    assert!(retained.contains("stage 299"));
    assert!(!retained.contains("TIMING LIMIT / MORE OMITTED"));
    assert_eq!(&pixels[640 * 480..], &[0x12345678; 16]);
    musha_framebuffer::set_output_enabled(true);
}

fn version() -> &'static str {
    include_str!("../../VERSION").trim()
}
