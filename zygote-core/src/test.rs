//
// Copyright (C) 2025 The Android Open-Source Project
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! This module contains functions and data used by tests.

use core::ffi::CStr;
use std::{env, ffi::OsStr, panic, path::PathBuf, sync::Mutex};

use crate::init_reporting_for_testing;

pub(crate) static MUTEX: Mutex<()> = Mutex::new(());

/// Path to a file in the system temp directory used for testing
pub const MOCK_FILE_PATH_1: &CStr = c"/tmp/mock_file_1";
/// Path to a file in the system temp directory used for testing
pub const MOCK_FILE_PATH_2: &CStr = c"/tmp/mock_file_2";
/// Path to a file in the system temp directory used for testing
pub const MOCK_FILE_PATH_3: &CStr = c"/tmp/mock_file_3";

/// Abstract socket name used for testing
pub const SOCKET_NAME_1: &str = "test_socket_abstract_1";
/// Abstract socket name used for testing
pub const SOCKET_NAME_2: &str = "test_socket_abstract_2";
/// Abstract socket name used for testing
pub const SOCKET_NAME_3: &str = "test_socket_abstract_3";

/// Path to a socket in the system temp directory used for testing
pub const SOCKET_PATH_1: &str = "/tmp/test_socket_bound_1";
/// Path to a socket in the system temp directory used for testing
pub const SOCKET_PATH_2: &str = "/tmp/test_socket_bound_2";
/// Path to a socket in the system temp directory used for testing
pub const SOCKET_PATH_3: &str = "/tmp/test_socket_bound_3";

/// Paths for test executables and libraries when running under `atest`.
pub struct ZygoteBinaryPaths {
    /// Path to `zygote_next` executable
    pub zygote_next: PathBuf,
    /// Path to `zygote_cli` executable
    pub zygote_cli: PathBuf,
    /// Path to `zygote_launch` executable
    pub zygote_launch: PathBuf,
    /// Path to `libmemmark.so` library
    pub libmemmark: PathBuf,
    /// Path to `libzygote_species_android_native.so` library
    pub libzygote_species_android_native: PathBuf,
    /// Path to `libzygote_species_libapp.so` library
    pub libzygote_species_libapp: PathBuf,
    /// Path to `libzygote_species_mock.so` library
    pub libzygote_species_mock: PathBuf,
}

impl ZygoteBinaryPaths {
    /// Create a new `ZygoteBinaryPaths` instance for use tests running under
    /// `atest`.
    pub fn new() -> Result<Self, std::io::Error> {
        // The executables and libraries the test depends on  are installed
        // alongside the executable.
        let android_test_root = env::current_dir()?;
        let android_test_lib64 = android_test_root.join("lib64");

        Ok(Self {
            zygote_next: android_test_root.join("zygote_next"),
            zygote_cli: android_test_root.join("zygote_cli"),
            zygote_launch: android_test_root.join("zygote_launch"),
            libmemmark: android_test_lib64.join("libmemmark.so"),
            libzygote_species_android_native: android_test_lib64
                .join("libzygote_species_android_native.so"),
            libzygote_species_libapp: android_test_lib64.join("libzygote_species_libapp.so"),
            libzygote_species_mock: android_test_lib64.join("libzygote_species_mock.so"),
        })
    }
}

/// Ensure that all test resources are removed from the system after a test run
pub fn cleanup() {
    let test_file_paths = [MOCK_FILE_PATH_1, MOCK_FILE_PATH_2, MOCK_FILE_PATH_3];

    let test_socket_paths = [SOCKET_PATH_1, SOCKET_PATH_2, SOCKET_PATH_3];

    close_all(test_file_paths.iter().map(|s| s.to_str().unwrap()));
    close_all(test_socket_paths.iter());
}

/// Unlink any of the provided file paths if they exist
fn close_all<T: AsRef<OsStr>>(paths: impl std::iter::Iterator<Item = T>) {
    for path_str in paths {
        let path = std::path::Path::new(&path_str);
        if path.exists() {
            std::fs::remove_file(path).unwrap();
        }
    }
}

/// Acquire the global test serialization lock before running the provided
/// test.  This ensures that tests evaluating behavior that requires a serial
/// environment don't interfere with each other.
#[track_caller]
pub fn manage_test<F: FnOnce() + panic::UnwindSafe>(test_body: F) {
    init_reporting_for_testing();
    let _guard = serialize_test();

    let unwind_result = panic::catch_unwind(test_body);
    cleanup();
    assert!(unwind_result.is_ok());
}

/// Acquire the global test serialization lock.
pub(crate) fn serialize_test<'a>() -> std::sync::MutexGuard<'a, ()> {
    loop {
        match crate::test::MUTEX.lock() {
            Ok(guard) => break guard,
            Err(..) => crate::test::MUTEX.clear_poison(),
        }
    }
}

#[test]
fn test_log_level_parser() {
    use crate::log_level_parser;

    assert_eq!(log_level_parser("off").unwrap(), log::LevelFilter::Off);
    assert_eq!(log_level_parser("error").unwrap(), log::LevelFilter::Error);
    assert_eq!(log_level_parser("warn").unwrap(), log::LevelFilter::Warn);
    assert_eq!(log_level_parser("info").unwrap(), log::LevelFilter::Info);
    assert_eq!(log_level_parser("debug").unwrap(), log::LevelFilter::Debug);
    assert_eq!(log_level_parser("trace").unwrap(), log::LevelFilter::Trace);

    assert_eq!(log_level_parser("0").unwrap(), log::LevelFilter::Off);
    assert_eq!(log_level_parser("1").unwrap(), log::LevelFilter::Error);
    assert_eq!(log_level_parser("2").unwrap(), log::LevelFilter::Warn);
    assert_eq!(log_level_parser("3").unwrap(), log::LevelFilter::Info);
    assert_eq!(log_level_parser("4").unwrap(), log::LevelFilter::Debug);
    assert_eq!(log_level_parser("5").unwrap(), log::LevelFilter::Trace);

    assert!(log_level_parser("invalid").is_err());
    assert!(log_level_parser("6").is_err());
}

#[test]
fn test_trace_level_parser() {
    use crate::trace_level_parser;

    assert_eq!(trace_level_parser("off").unwrap(), tracing::level_filters::LevelFilter::OFF);
    assert_eq!(trace_level_parser("error").unwrap(), tracing::level_filters::LevelFilter::ERROR);
    assert_eq!(trace_level_parser("warn").unwrap(), tracing::level_filters::LevelFilter::WARN);
    assert_eq!(trace_level_parser("info").unwrap(), tracing::level_filters::LevelFilter::INFO);
    assert_eq!(trace_level_parser("debug").unwrap(), tracing::level_filters::LevelFilter::DEBUG);
    assert_eq!(trace_level_parser("trace").unwrap(), tracing::level_filters::LevelFilter::TRACE);

    assert_eq!(trace_level_parser("0").unwrap(), tracing::level_filters::LevelFilter::OFF);
    assert_eq!(trace_level_parser("1").unwrap(), tracing::level_filters::LevelFilter::ERROR);
    assert_eq!(trace_level_parser("2").unwrap(), tracing::level_filters::LevelFilter::WARN);
    assert_eq!(trace_level_parser("3").unwrap(), tracing::level_filters::LevelFilter::INFO);
    assert_eq!(trace_level_parser("4").unwrap(), tracing::level_filters::LevelFilter::DEBUG);
    assert_eq!(trace_level_parser("5").unwrap(), tracing::level_filters::LevelFilter::TRACE);

    assert!(trace_level_parser("invalid").is_err());
    assert!(trace_level_parser("6").is_err());
}
