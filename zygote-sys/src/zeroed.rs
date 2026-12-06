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

//! This module provides utilities for ensuring zero-initialization.

use std::ops::{Deref, DerefMut};

/// An Array wrapper used to guarantee zero-initialization.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(transparent)]
pub struct Buffer<const N: usize = { crate::BUFFER_SIZE_DEFAULT }> {
    inner: [u8; N],
}

impl<const N: usize> Buffer<N> {
    /// Create a new zero-initialized Array
    pub fn new() -> Self {
        Self { inner: [0u8; N] }
    }

    /// Return the size of the Array
    pub const fn size(&self) -> usize {
        // Pedantic, sure, but we might make the element type generic in the
        // future.
        N * std::mem::size_of::<u8>()
    }
}

impl<const N: usize> Default for Buffer<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> AsRef<[u8; N]> for Buffer<N> {
    fn as_ref(&self) -> &[u8; N] {
        &self.inner
    }
}

impl<const N: usize> AsMut<[u8; N]> for Buffer<N> {
    fn as_mut(&mut self) -> &mut [u8; N] {
        &mut self.inner
    }
}

impl<const N: usize> Deref for Buffer<N> {
    type Target = [u8; N];

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl<const N: usize> DerefMut for Buffer<N> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}
