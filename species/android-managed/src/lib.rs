//
// Copyright (C) 2026 The Android Open-Source Project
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

//! Implementation of the Species trait for Android Managed Applications.

use core::ffi::{CStr, c_int};

use thiserror::Error;

use zygote::{
    file_descriptors::{Action as FDAction, Context},
    species::{Species, SpeciesPtr},
};
use zygote_messages::{self as messages, SpawnParamsCommon, SpawnPayload};
use zygote_sys::{self as sys, procfs::debug_assert_single_threaded};

mod arguments;
mod arguments_builder;
mod registrar;

/// An Error type for the AndroidManaged library.
#[derive(Debug, Error)]
pub enum Error {
    /// A failure was encountered when building the JVM
    #[error(transparent)]
    JvmFailure(#[from] jni::vm::JvmError),
    /// A failure was encountered when watching a system property
    #[error(transparent)]
    PropertyWatchFailure(
        #[from] rustutils::android::system_properties::error::PropertyWatcherError,
    ),
    /// A failure was encountered when reading a system property
    #[error(transparent)]
    SystemPropertyFailure(#[from] rustutils::android::system_properties::error::SysPropError),
    /// A required system property was missing or empty.
    #[error("Required system property {0} is empty or missing")]
    MissingProperty(String),
}

/// Behaviors for launching managed Android applications.
#[derive(Debug)]
pub struct App;

#[allow(unused_variables)]
impl Species for App {
    fn bound_abstract_socket_is_allowed(&self, context: Context, name: &str) -> bool {
        false
    }

    fn bound_socket_path_is_allowed(&self, context: Context, path: &str) -> bool {
        false
    }

    fn clone(&self) -> SpeciesPtr {
        Box::new(App {})
    }

    fn file_is_allowed(&self, context: Context, path: &CStr) -> bool {
        false
    }

    fn gestate(&self, spawn_params: &SpawnParamsCommon, spawn_payload: &SpawnPayload) -> ! {
        todo!();
    }

    fn get_file_action(&self, context: Context, path: &CStr) -> Option<FDAction> {
        None
    }

    fn get_peer_socket_action(&self, context: Context, path: &str) -> Option<FDAction> {
        None
    }

    fn get_socket_env_var_prefix(&self) -> &'static str {
        "ANDROID_SOCKET_"
    }

    fn handle_sigchld(&self, pid: libc::pid_t, uid: libc::uid_t, status: c_int) {
        todo!();
    }

    fn is_spawn_payload_type(&self, message: &messages::SpawnPayload) -> bool {
        matches!(
            message,
            SpawnPayload::AndroidManaged { .. } | SpawnPayload::AndroidManagedSubspecies { .. }
        )
    }

    fn name(&self) -> &'static str {
        "android-managed-app"
    }

    fn on_fork_subspecies(&self, subspecies_name: &str, latency_ms: i64) {
        todo!();
    }

    fn on_server_destroy(&self) {
        todo!();
    }

    fn on_server_ready(&self) {
        todo!();
    }

    fn on_start(&self) {
        todo!();
    }

    fn peer_socket_path_is_allowed(&self, context: Context, path: &str) -> bool {
        false
    }

    fn prefork(&mut self) {
        debug_assert_single_threaded();
    }

    fn preload(&self) -> Result<(), zygote::species::Error> {
        Ok(())
    }

    fn re_initialize_epilogue(&self, spawn_params: &SpawnParamsCommon) {
        todo!();
    }

    fn re_initialize_prologue(
        &self,
        spawn_params: &SpawnParamsCommon,
        spawn_payload: &SpawnPayload,
    ) {
        debug_assert_single_threaded();

        todo!();
    }

    fn set_seccomp_filters(&self, spawn_params: &SpawnParamsCommon, spawn_payload: &SpawnPayload) {
        todo!();
    }

    #[tracing::instrument(skip_all)]
    fn speciate(&self, payload: &SpawnPayload) {
        todo!();
    }

    fn sync_fd_state(&self) {
        // We need to call `__android_log_close` to close the logger FDs to sync the internal state
        // of LogdSocket.
        // c.f. https://cs.android.com/android/platform/superproject/main/+/main:system/logging/liblog/logd_writer.cpp;l=57
        sys::android::log_close();
    }

    //
    // Helper functions
    //

    #[cfg(any(test, feature = "test"))]
    fn allowlists_are_fresh(&self) -> bool {
        todo!();
    }
}

/// Return an instance of the [App] species.
#[unsafe(no_mangle)]
pub fn load_species() -> SpeciesPtr {
    Box::new(App {})
}
