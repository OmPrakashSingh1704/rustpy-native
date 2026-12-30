
// ---- The system ----

/// What programs need from the operating system, apart from files. In the
/// playground, which runs them in a browser, the page provides it.
#[cfg(not(target_family = "wasm"))]
mod system {
    use std::io::{BufRead, IsTerminal, Write};
    pub use std::process::exit;
    pub use std::thread::sleep;
    pub use std::time::Instant;

    pub fn print(text: &[u8]) -> std::io::Result<()> {
        let mut stdout = std::io::stdout().lock();
        stdout.write_all(text).and_then(|_| stdout.flush())
    }

    pub fn print_error(text: &str) {
        let _ = std::io::stderr().write_all(text.as_bytes());
    }

    pub fn is_terminal() -> bool {
        std::io::stdout().is_terminal()
    }

    pub fn read_line(line: &mut Vec<u8>) -> std::io::Result<usize> {
        std::io::stdin().lock().read_until(b'\n', line)
    }

    pub fn since_1970() -> std::time::Duration {
        std::time::UNIX_EPOCH.elapsed().unwrap_or_default()
    }

    /// By how many seconds local time is ahead of UTC at a time.
    pub fn zone_offset(seconds: i64) -> Option<i64> {
        // `struct tm`: seconds, minutes, hours, day, month, years since 1900 and
        // more, which differs between systems.
        let mut parts = [0i64; 16];
        let parts = parts.as_mut_ptr() as *mut i32;
        #[cfg(windows)]
        let found = {
            extern "C" {
                fn _localtime64_s(parts: *mut i32, seconds: *const i64) -> i32;
            }
            unsafe { _localtime64_s(parts, &seconds) == 0 }
        };
        #[cfg(not(windows))]
        let found = {
            extern "C" {
                fn tzset();
                fn localtime_r(seconds: *const i64, parts: *mut i32) -> *mut i32;
            }
            unsafe {
                tzset();
                !localtime_r(&seconds, parts).is_null()
            }
        };
        if !found {
            return None;
        }
        let part = |index: usize| unsafe { *parts.add(index) as i64 };
        // The day of the year is at index 7.
        let year = part(5) + 1899;
        let days = year * 365 + year / 4 - year / 100 + year / 400 + part(7) - 719162;
        Some(((days * 24 + part(2)) * 60 + part(1)) * 60 + part(0) - seconds)
    }

    pub fn arguments() -> Vec<String> {
        std::env::args_os().map(|arg| arg.to_string_lossy().into_owned()).collect()
    }
}

#[cfg(target_family = "wasm")]
mod system {
    use std::time::Duration;

    extern "C" {
        /// Prints to the output (1) or the errors (2).
        fn page_print(stream: i32, text: *const u8, len: usize);
        /// Copies at most `len` bytes of a line of input. Returns how many.
        fn page_read(text: *mut u8, len: usize) -> usize;
        fn page_exit(code: i32) -> !;
        fn page_sleep(milliseconds: f64);
        /// Milliseconds since 1970.
        fn page_time() -> f64;
        /// By how many seconds local time is ahead of UTC at a time.
        fn page_zone(seconds: f64) -> f64;
        /// Whether someone waits for each line of the output.
        fn page_live() -> bool;
    }

    /// Runs the program and returns its exit code.
    #[no_mangle]
    pub extern "C" fn page_start() -> i32 {
        let code = super::run_program();
        super::flush();
        code
    }

    /// Memory for the program's constants.
    #[no_mangle]
    pub extern "C" fn page_reserve(size: usize) -> *mut u64 {
        Box::leak(vec![0u64; size.div_ceil(8)].into_boxed_slice()).as_mut_ptr()
    }

    #[derive(Clone, Copy, PartialEq, PartialOrd)]
    pub struct Instant(f64);

    impl Instant {
        pub fn now() -> Instant {
            Instant(unsafe { page_time() })
        }

        pub fn elapsed(self) -> Duration {
            Instant::now() - self
        }
    }

    impl std::ops::Add<Duration> for Instant {
        type Output = Instant;
        fn add(self, time: Duration) -> Instant {
            Instant(self.0 + time.as_secs_f64() * 1e3)
        }
    }

    impl std::ops::Sub for Instant {
        type Output = Duration;
        fn sub(self, other: Instant) -> Duration {
            Duration::from_secs_f64((self.0 - other.0).max(0.0) / 1e3)
        }
    }

    pub fn exit(code: i32) -> ! {
        unsafe { page_exit(code) }
    }

    pub fn sleep(time: Duration) {
        unsafe { page_sleep(time.as_secs_f64() * 1e3) }
    }

    pub fn print(text: &[u8]) -> std::io::Result<()> {
        unsafe { page_print(1, text.as_ptr(), text.len()) };
        Ok(())
    }

    pub fn print_error(text: &str) {
        unsafe { page_print(2, text.as_ptr(), text.len()) }
    }

    pub fn is_terminal() -> bool {
        unsafe { page_live() }
    }
    
    pub fn read_line(line: &mut Vec<u8>) -> std::io::Result<usize> {
        let before = line.len();
        while line.len() == before || line.last() != Some(&b'\n') {
            let mut part = [0; 1024];
            match unsafe { page_read(part.as_mut_ptr(), part.len()) } {
                0 => break,
                count => line.extend_from_slice(&part[..count]),
            }
        }
        Ok(line.len() - before)
    }

    pub fn since_1970() -> Duration {
        Duration::from_secs_f64(unsafe { page_time() } / 1e3)
    }

    pub fn zone_offset(seconds: i64) -> Option<i64> {
        let offset = unsafe { page_zone(seconds as f64) };
        offset.is_finite().then_some(offset as i64)
    }

    pub fn arguments() -> Vec<String> {
        vec!["main.py".into()]
    }
}
