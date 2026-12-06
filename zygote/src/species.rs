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

//! "Species" are an abstraction over the preloaded resources, process
//! creation details, and control flow transfer mechanism utilized by different
//! clients of the Zygote process server architecture.

use core::ffi::{CStr, c_int};
use std::{env, fmt::Debug, path::Path};

use libloading::os::unix::{Library, RTLD_GLOBAL, RTLD_NOW, Symbol};
use thiserror::Error;

use crate::file_descriptors::{Action, Context};
use zygote_messages::{SpawnParamsCommon, SpawnPayload};

/// Function name for the Species constructor in shared libraries.
pub const CONSTRUCTOR_SYMBOL_NAME: &CStr = c"load_species";

/// Configuration errors
#[derive(Clone, Debug, Error)]
pub enum Error {
    /// Unable to locate the constructor function in the shared library
    #[error("Species constructor not found")]
    ConstructorNotFound,

    /// The species library was not found
    #[error("Species library not found")]
    LibraryNotFound,

    /// There was an error when loading the species library
    #[error("Species library failed to load")]
    LibraryFailedToLoad,

    /// There was an error when preloading resources for the species
    #[error("Species preload failed")]
    PreloadFailure,
}

/// An entry structure for allow lists.
pub struct AllowListEntry<T: Debug + ?Sized + 'static> {
    /// Path, name, or other data associated with the entry.
    pub data: &'static T,
    /// Action for the [`crate::file_descriptors::FileDescriptorRegistry`] to
    /// take after a fork.
    pub action: Action,

    /// A brief description of why the path/name is in the allow list.
    #[cfg(any(test, feature = "test"))]
    pub reason: &'static str,
    /// The username of the person who last reviewed the entry.
    #[cfg(any(test, feature = "test"))]
    pub reviewer: &'static str,
    /// The date the entry was last reviewed.  Expected format: "YYYY-MM-DD"
    #[cfg(any(test, feature = "test"))]
    pub reviewed: &'static str,
}

impl<T: Debug + ?Sized + 'static> std::borrow::Borrow<T> for &AllowListEntry<T> {
    fn borrow(&self) -> &T {
        self.data
    }
}

impl<T: Debug + ?Sized + 'static> AllowListEntry<T> {
    /// A constructor for [`FileAllowListEntry`] structs
    //
    // Depending on feature selection this function may not be used.
    #[allow(unused_variables)]
    pub const fn new(
        data: &'static T,
        action: Action,
        reason: &'static str,
        reviewer: &'static str,
        reviewed: &'static str,
    ) -> Self {
        #[cfg(not(any(test, feature = "test")))]
        return AllowListEntry { data, action };

        #[cfg(any(test, feature = "test"))]
        return AllowListEntry { data, action, reason, reviewer, reviewed };
    }
}

/// A collection of callbacks implemented by Zygote payloads that determine
/// runtime behaviors such as preloading, process creation, and transfer
/// of control flow.
pub trait Species: std::fmt::Debug {
    /// Returns true if a bound abstract socket name is allowed to be registered
    fn bound_abstract_socket_is_allowed(&self, context: Context, name: &str) -> bool;

    /// Returns true if a bound socket path is allowed to be registered
    fn bound_socket_path_is_allowed(&self, context: Context, name: &str) -> bool;

    /// Clone the species's state.
    fn clone(&self) -> SpeciesPtr;

    /// Attempt to fetch the socket FD for the Zygote from the environment
    fn get_socket_env_var_prefix(&self) -> &'static str {
        "ZYGOTE_SOCKET_"
    }

    /// Returns true if the file is allowed to be registered
    fn file_is_allowed(&self, context: Context, path: &CStr) -> bool;

    /// Take over control flow for the new process
    fn gestate(&self, spawn_params: &SpawnParamsCommon, spawn_payload: &SpawnPayload) -> !;

    /// Returns the default action for a given file path
    fn get_file_action(&self, context: Context, path: &CStr) -> Option<Action>;

    /// Returns the default action for the given path to a connected socket
    fn get_peer_socket_action(&self, context: Context, path: &str) -> Option<Action>;

    /// Return true if the provided payload is associated with this species
    fn is_spawn_payload_type(&self, message: &SpawnPayload) -> bool;

    /// Returns the name of the species; currently this is used for logging/reporting
    fn name(&self) -> &'static str;

    /// A callback called when the zygote server starts.
    fn on_start(&self) {}

    /// A callback called when the zygote server in the parent process is ready.
    fn on_server_ready(&self) {}

    /// A callback called when the zygote server in the parent process is being destroyed.
    fn on_server_destroy(&self) {}

    /// A callback called after a process is forked in the parent process.
    fn on_fork_subspecies(&self, _process_name: &str, _latency_ms: i64) {}

    /// Returns true if a peer socket path is allowed to be registered
    fn peer_socket_path_is_allowed(&self, context: Context, name: &str) -> bool;

    /// Perform pre-fork preparation and gather data that will later be used to
    /// re-initialize the child process.
    fn prefork(&mut self);

    /// Called during server initialization (after `on_start` but before
    /// `on_server_ready`), this callback allows species to preload resources
    /// used by new processes.
    ///
    /// Preloaded libraries are not allowed to create persistent threads.  If
    /// additional threads exist after the preload event an assertion will fail
    /// and terminate the Zygote process.
    fn preload(&self) -> Result<(), Error>;

    /// Child-process re-initialization logic that runs before the rest of the
    /// code in [`child_process::re_initialize`]
    fn re_initialize_epilogue(&self, spawn_params: &SpawnParamsCommon);

    /// Child-process re-initialization logic that runs before the rest of the
    /// code in [`child_process::re_initialize`]
    fn re_initialize_prologue(
        &self,
        spawn_params: &SpawnParamsCommon,
        spawn_payload: &SpawnPayload,
    );

    /// A callback for setting SecComp filters
    fn set_seccomp_filters(&self, spawn_params: &SpawnParamsCommon, spawn_payload: &SpawnPayload);

    /// Perform post-fork work in the new child zygote process.
    ///
    /// Preloaded libraries are not allowed to create persistent threads.  If
    /// additional threads exist after the preload event an assertion will fail
    /// and terminate the Zygote process.
    fn speciate(&self, payload: &SpawnPayload);

    /// Syncs the internal state of file descriptors in libraries like liblog.
    fn sync_fd_state(&self);

    /// Handle a SIGCHLD signal.
    fn handle_sigchld(&self, _pid: libc::pid_t, _uid: libc::uid_t, _status: c_int) {}

    //
    // Helper functions
    //

    /// Checks for stale entries, printing any that it finds.  Returns true if
    /// all of the entries are fresh.
    #[cfg(any(test, feature = "test"))]
    fn allowlists_are_fresh(&self) -> bool;

    /// Attempt to fetch the socket FD for a given Zygote from the environment
    fn get_socket_env_var(&self, name: &String) -> Option<String> {
        env::var(format!("{}{}", self.get_socket_env_var_prefix(), name)).ok()
    }
}

/// A mutable reference type for a Species trait implementation.
pub type SpeciesRef<'a> = &'a mut dyn Species;

/// A pointer to a dynamic Species trait implementation.
pub type SpeciesPtr = Box<dyn Species>;

/// Load the specified library (with RTLD_NOW | RTLD_GLOBAL) and extract the
/// species' constructor function.  The reference to the library is forgotten,
/// allowing it to stay in memory for the lifetime of the process.
///
/// # Safety
/// The caller must ensure that `path` has the following properties:
///   * It exists
///   * It points to a valid shared library
///   * The shared library contains a valid constructor function with the name
///     specified by [`CONSTRUCTOR_SYMBOL_NAME`]
pub unsafe fn link_library_and_extract_constructor(
    path: impl AsRef<Path>,
) -> Result<Symbol<fn() -> SpeciesPtr>, Error> {
    if !path.as_ref().exists() {
        return Err(Error::LibraryNotFound);
    }

    // SAFETY: The library path is obtained from the user, who is
    //         considered a trusted source.  The path has been verified
    //         to exist and the result of the `dlopen()` call is
    //         checked.
    let library = unsafe { Library::open(Some(path.as_ref()), RTLD_NOW | RTLD_GLOBAL) }
        .map_err(|_| Error::LibraryFailedToLoad)?;

    let constructor: Symbol<fn() -> SpeciesPtr> =
        // SAFETY: The symbol name is part of the API for the Zygote architecture.
        unsafe { library.get(CONSTRUCTOR_SYMBOL_NAME.to_bytes()) }.map_err(|_| Error::ConstructorNotFound)?;

    // This library should never be unloaded so we forget it here.
    std::mem::forget(library);

    Ok(constructor)
}

/// Utilities and test functions.
#[cfg(any(test, feature = "test"))]
pub mod test {
    use super::*;

    /// Maximum length of time between allow-list entry audits
    const ALLOWLIST_AUDIT_DAYS_STALE: i64 = 365;
    const ALLOWLIST_AUDIT_DAYS_WARN: i64 = 335;

    enum DateFreshness {
        Fresh,
        Warn,
        Stale,
    }

    impl TryFrom<&str> for DateFreshness {
        type Error = chrono::format::ParseError;

        fn try_from(value: &str) -> Result<Self, Self::Error> {
            let reviewed_date = chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(
                chrono::NaiveDate::parse_from_str(value, "%Y-%m-%d")?.into(),
                chrono::Utc,
            );

            let review_delta = chrono::Utc::now() - reviewed_date;
            if review_delta >= chrono::TimeDelta::days(ALLOWLIST_AUDIT_DAYS_STALE) {
                Ok(DateFreshness::Stale)
            } else if review_delta >= chrono::TimeDelta::days(ALLOWLIST_AUDIT_DAYS_WARN) {
                Ok(DateFreshness::Warn)
            } else {
                Ok(DateFreshness::Fresh)
            }
        }
    }

    /// Verify that all allow list entries have been updated within the last
    /// [`DateFreshness::Stale`] time period.
    pub fn allowlist_entries_are_fresh<'a, T: Debug + ?Sized + 'static>(
        list: impl Iterator<Item = &'a AllowListEntry<T>>,
    ) -> bool {
        list.fold(true, |acc, entry| match entry.reviewed.try_into() {
            Ok(DateFreshness::Fresh) => acc,
            Ok(DateFreshness::Warn) => {
                log::warn!("Allow list entry is not fresh: {:?}", entry.data);
                acc
            }
            Ok(DateFreshness::Stale) => {
                log::error!("Allow list entry is stale: {:?}", entry.data);
                false
            }
            Err(e) => {
                log::error!("{e}");
                false
            }
        })
    }

    #[test]
    fn date_is_fresh_today() {
        let today = chrono::Utc::now().format("%Y-%m-%d").to_string();
        let freshness: Result<DateFreshness, _> = today.as_str().try_into();
        assert!(matches!(freshness, Ok(DateFreshness::Fresh)));
    }

    #[test]
    fn date_is_fresh_recent() {
        let recent_date =
            (chrono::Utc::now() - chrono::TimeDelta::days(10)).format("%Y-%m-%d").to_string();
        let freshness: Result<DateFreshness, _> = recent_date.as_str().try_into();
        assert!(matches!(freshness, Ok(DateFreshness::Fresh)));
    }

    #[test]
    fn date_is_stale() {
        let old_date = (chrono::Utc::now() - chrono::TimeDelta::days(ALLOWLIST_AUDIT_DAYS_STALE))
            .format("%Y-%m-%d")
            .to_string();
        let freshness: Result<DateFreshness, _> = old_date.as_str().try_into();
        assert!(matches!(freshness, Ok(DateFreshness::Stale)));
    }

    #[test]
    fn date_is_at_freshness_boundary() {
        let just_fresh_date = (chrono::Utc::now()
            - chrono::TimeDelta::days(ALLOWLIST_AUDIT_DAYS_WARN - 1))
        .format("%Y-%m-%d")
        .to_string();
        let freshness: Result<DateFreshness, _> = just_fresh_date.as_str().try_into();
        assert!(matches!(freshness, Ok(DateFreshness::Fresh)));

        let just_warn_date = (chrono::Utc::now()
            - chrono::TimeDelta::days(ALLOWLIST_AUDIT_DAYS_WARN))
        .format("%Y-%m-%d")
        .to_string();
        let freshness: Result<DateFreshness, _> = just_warn_date.as_str().try_into();
        assert!(matches!(freshness, Ok(DateFreshness::Warn)));

        let just_stale_date = (chrono::Utc::now()
            - chrono::TimeDelta::days(ALLOWLIST_AUDIT_DAYS_STALE))
        .format("%Y-%m-%d")
        .to_string();
        let freshness: Result<DateFreshness, _> = just_stale_date.as_str().try_into();
        assert!(matches!(freshness, Ok(DateFreshness::Stale)));
    }

    #[test]
    fn date_is_fresh_panics_on_invalid_date() {
        let freshness: Result<DateFreshness, _> = "invalid-date".try_into();
        assert!(freshness.is_err());
    }
}
