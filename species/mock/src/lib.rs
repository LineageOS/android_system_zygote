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

//! A mock species implementation used for testing.

use core::ffi::CStr;

use itertools::Itertools;

use zygote::{
    file_descriptors::{Action as FDAction, Context},
    species::{AllowListEntry, Species, SpeciesPtr},
};
use zygote_messages::{self as messages, SpawnParamsCommon, SpawnPayload};

#[rustfmt::skip]
static ALLOWED_FILE_PATHS: &[AllowListEntry<CStr>] = &[
    AllowListEntry::new(zygote_core::test::MOCK_FILE_PATH_1, FDAction::Ignore, "Test the allowed-paths functionality", "testname", "2026-02-19"),
];

#[rustfmt::skip]
static ALLOWED_SOCKET_NAMES: &[AllowListEntry<str>] = &[
    AllowListEntry::new(zygote_core::test::SOCKET_NAME_1, FDAction::Ignore, "Test the allowed-socket-names functionality","testname", "2026-02-19"),
];

#[rustfmt::skip]
static ALLOWED_SOCKET_PATHS: &[AllowListEntry<str>] = &[
    AllowListEntry::new(zygote_core::test::SOCKET_PATH_1, FDAction::Ignore, "Test the allowed-socket-paths functionality","testname", "2026-02-19"),
];

/// Behaviors for testing the Zygote process server.
///
/// See: https://en.wikipedia.org/wiki/Mock_Turtle
#[derive(Debug)]
pub struct Turtle {
    /// A dummy field used to ensure that species can contain data.
    foo: u32,
}

impl Species for Turtle {
    fn bound_abstract_socket_is_allowed(&self, _context: Context, name: &str) -> bool {
        ALLOWED_SOCKET_NAMES.iter().contains(name)
    }

    fn bound_socket_path_is_allowed(&self, _context: Context, path: &str) -> bool {
        ALLOWED_SOCKET_PATHS.iter().contains(path)
    }

    fn clone(&self) -> SpeciesPtr {
        Box::new(Self { foo: self.foo })
    }

    fn file_is_allowed(&self, context: Context, path: &CStr) -> bool {
        if context == Context::PostSpeciation {
            true
        } else {
            ALLOWED_FILE_PATHS.iter().contains(path)
        }
    }

    fn get_file_action(&self, context: Context, path: &CStr) -> Option<FDAction> {
        if context == Context::PostSpeciation {
            Some(FDAction::Ignore)
        } else {
            ALLOWED_FILE_PATHS.iter().find(|entry| entry.data == path).map(|entry| entry.action)
        }
    }

    fn get_peer_socket_action(&self, _context: Context, path: &str) -> Option<FDAction> {
        ALLOWED_SOCKET_PATHS.iter().find(|entry| entry.data == path).map(|entry| entry.action)
    }

    fn gestate(&self, _spawn_params: &SpawnParamsCommon, spawn_payload: &SpawnPayload) -> ! {
        if let SpawnPayload::Mock { name } = spawn_payload {
            println!("Hello from the child process.  My name is {name}");
            std::process::exit(0)
        } else {
            panic!("Invalid spawn payload for species {}: {:?}", self.name(), spawn_payload);
        }
    }

    fn is_spawn_payload_type(&self, message: &messages::SpawnPayload) -> bool {
        matches!(message, SpawnPayload::Mock { .. })
    }

    fn name(&self) -> &'static str {
        "turtle"
    }

    fn peer_socket_path_is_allowed(&self, _context: Context, path: &str) -> bool {
        ALLOWED_SOCKET_PATHS.iter().any(|entry| entry.data == path)
    }

    fn prefork(&mut self) {
        // Nothing to do here
    }

    fn preload(&self) -> Result<(), zygote::species::Error> {
        Ok(())
    }

    fn re_initialize_epilogue(&self, _spawn_params: &SpawnParamsCommon) {
        // Nothing to do here
    }

    fn re_initialize_prologue(
        &self,
        _spawn_params: &SpawnParamsCommon,
        _spawn_payload: &SpawnPayload,
    ) {
        // Nothing to do here
    }

    fn speciate(&self, _payload: &SpawnPayload) {
        // Nothing to do here
    }

    fn set_seccomp_filters(&self, _spawn_params: &SpawnParamsCommon, _payload: &SpawnPayload) {
        // Nothing to do here
    }

    fn sync_fd_state(&self) {
        // Nothing to do here
    }

    //
    // Helper functions
    //

    #[cfg(any(test, feature = "test"))]
    fn allowlists_are_fresh(&self) -> bool {
        use zygote::species::test::allowlist_entries_are_fresh;

        // Capture results separately to avoid short-circuiting.  We want to
        // print out all expired entries.
        let file_path_res = allowlist_entries_are_fresh(ALLOWED_FILE_PATHS.iter());
        let socket_path_res = allowlist_entries_are_fresh(ALLOWED_SOCKET_PATHS.iter());
        let socket_name_res = allowlist_entries_are_fresh(ALLOWED_SOCKET_NAMES.iter());

        file_path_res && socket_name_res && socket_path_res
    }
}

/// Return an instance of the [Turtle] species.
#[unsafe(no_mangle)]
pub fn load_species() -> SpeciesPtr {
    // On Android the logging state is contained in a shared library that is
    // initialized by the executable.
    #[cfg(not(target_os = "android"))]
    {
        let trace_guard = zygote_core::init_reporting(
            "zygote_species_mock",
            log::LevelFilter::Debug,
            tracing::level_filters::LevelFilter::DEBUG,
        );
        std::mem::forget(trace_guard);
    }

    Box::new(Turtle { foo: 42 })
}
