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

//! Extensions for the [`jni::InitArgsBuilder`] type.

use std::borrow::Cow;

use jni::InitArgsBuilder;
use rustutils::android::system_properties;

use crate::Error;

pub(crate) type Result<T> = std::result::Result<T, Error>;

#[derive(Clone, Copy, Debug)]
pub(crate) enum PropertyScope {
    Compiler,
    ImageCompiler,
}

impl PropertyScope {
    pub(crate) const FLAG_COMPILER: &'static str = "-Xcompiler-option";
    pub(crate) const FLAG_IMAGE_COMPILER: &'static str = "-Ximage-compiler-option";

    pub(crate) const fn as_str(&self) -> &'static str {
        match self {
            PropertyScope::Compiler => Self::FLAG_COMPILER,
            PropertyScope::ImageCompiler => Self::FLAG_IMAGE_COMPILER,
        }
    }
}

impl AsRef<str> for PropertyScope {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl<'a> From<PropertyScope> for Cow<'a, str> {
    fn from(scope: PropertyScope) -> Self {
        scope.as_str().into()
    }
}

impl From<PropertyScope> for &'static str {
    fn from(scope: PropertyScope) -> Self {
        scope.as_str()
    }
}

/// Extension methods for [`InitArgsBuilder`] to facilitate conditional and property-based options.
// Uncalled methods are allowed for completeness.
#[allow(unused)]
pub(crate) trait InitArgsBuilderExt<'a>: Sized {
    /// Add an optional option to the builder.
    fn optional<T>(self, opt: Option<T>) -> Self
    where
        T: AsRef<str> + Into<Cow<'a, str>>;
    /// Add multiple option strings to the builder.
    fn options(self, opts: &'a [&str]) -> Self;
    /// Conditionally add an option string if `condition` is true.
    fn cond_option(self, condition: bool, option: &'a str) -> Self;
    /// Conditionally add multiple option strings if `condition` is true.
    fn cond_options(self, condition: bool, options: &'a [&str]) -> Self;
    /// Add `t_options` if `condition` is true, otherwise add `f_options`.
    fn ite_options(self, condition: bool, t_options: &'a [&str], f_options: &'a [&str]) -> Self;

    /// Execute a builder closure.
    fn block(self, blk: impl FnOnce(InitArgsBuilder<'a>) -> InitArgsBuilder<'a>) -> Self;
    /// Execute a builder closure if `condition` is true.
    fn cond(
        self,
        condition: bool,
        block: impl FnOnce(InitArgsBuilder<'a>) -> InitArgsBuilder<'a>,
    ) -> Self;
    /// Execute `t_block` if `condition` is true, otherwise execute `f_block`.
    fn ite(
        self,
        condition: bool,
        t_block: impl FnOnce(InitArgsBuilder<'a>) -> InitArgsBuilder<'a>,
        f_block: impl FnOnce(InitArgsBuilder<'a>) -> InitArgsBuilder<'a>,
    ) -> Self;
    /// Execute `block` if `opt` is [`Some`].
    fn optional_block<T>(
        self,
        opt: Option<T>,
        block: impl FnOnce(InitArgsBuilder<'a>, &T) -> InitArgsBuilder<'a>,
    ) -> Self;

    /// Execute a fallible builder closure.
    fn try_block(
        self,
        blk: impl FnOnce(InitArgsBuilder<'a>) -> Result<InitArgsBuilder<'a>>,
    ) -> Result<Self>;
    /// Execute a fallible builder closure if `condition` is true.
    fn try_cond(
        self,
        condition: bool,
        block: impl FnOnce(InitArgsBuilder<'a>) -> Result<InitArgsBuilder<'a>>,
    ) -> Result<Self>;
    /// Execute fallible `t_block` if `condition` is true, otherwise execute fallible `f_block`.
    fn try_ite(
        self,
        condition: bool,
        t_block: impl FnOnce(InitArgsBuilder<'a>) -> Result<InitArgsBuilder<'a>>,
        f_block: impl FnOnce(InitArgsBuilder<'a>) -> Result<InitArgsBuilder<'a>>,
    ) -> Result<Self>;
    /// Execute fallible `block` if `opt` is [`Some`].
    fn try_optional_block<T>(
        self,
        opt: Option<T>,
        block: impl FnOnce(InitArgsBuilder<'a>, &T) -> Result<InitArgsBuilder<'a>>,
    ) -> Result<Self>;
    /// Try reading a system property and adding it with a flag prefix, falling back to `default`.
    fn try_sysprop(self, key: &str, flag: &str, default: Option<&str>) -> Result<Self>;
    /// Try reading a system property and adding it as a compiler option.
    fn try_scoped_sysprop(self, scope: PropertyScope, key: &str, flag: &str) -> Result<Self>;
    /// Try reading a system property and adding it as a compiler runtime option.
    fn try_scoped_runtime_sysprop(
        self,
        scope: PropertyScope,
        key: &str,
        flag: &str,
    ) -> Result<Self>;
    /// Try reading a system property containing extra space-separated flags.
    fn try_extra_opts(self, scope: Option<PropertyScope>, key: &str) -> Result<Self>;
}

impl<'a> InitArgsBuilderExt<'a> for InitArgsBuilder<'a> {
    fn optional<T>(self, opt: Option<T>) -> Self
    where
        T: AsRef<str> + Into<Cow<'a, str>>,
    {
        if let Some(opt) = opt { self.option(opt) } else { self }
    }

    fn options(self, opts: &'a [&str]) -> Self {
        opts.iter().fold(self, |b, opt| b.option(*opt))
    }

    fn cond_option(self, condition: bool, option: &'a str) -> Self {
        if condition { self.option(option) } else { self }
    }

    fn cond_options(self, condition: bool, options: &'a [&str]) -> Self {
        if condition { self.options(options) } else { self }
    }

    fn ite_options(self, condition: bool, t_options: &'a [&str], f_options: &'a [&str]) -> Self {
        if condition { self.options(t_options) } else { self.options(f_options) }
    }

    fn block(self, blk: impl FnOnce(InitArgsBuilder<'a>) -> InitArgsBuilder<'a>) -> Self {
        blk(self)
    }

    fn cond(
        self,
        condition: bool,
        block: impl FnOnce(InitArgsBuilder<'a>) -> InitArgsBuilder<'a>,
    ) -> Self {
        if condition { block(self) } else { self }
    }

    fn ite(
        self,
        condition: bool,
        t_block: impl FnOnce(InitArgsBuilder<'a>) -> InitArgsBuilder<'a>,
        f_block: impl FnOnce(InitArgsBuilder<'a>) -> InitArgsBuilder<'a>,
    ) -> Self {
        if condition { t_block(self) } else { f_block(self) }
    }

    fn optional_block<T>(
        self,
        opt: Option<T>,
        block: impl FnOnce(InitArgsBuilder<'a>, &T) -> InitArgsBuilder<'a>,
    ) -> Self {
        match opt {
            Some(t) => block(self, &t),
            None => self,
        }
    }

    fn try_block(
        self,
        blk: impl FnOnce(InitArgsBuilder<'a>) -> Result<InitArgsBuilder<'a>>,
    ) -> Result<Self> {
        blk(self)
    }

    fn try_cond(
        self,
        condition: bool,
        block: impl FnOnce(InitArgsBuilder<'a>) -> Result<InitArgsBuilder<'a>>,
    ) -> Result<Self> {
        if condition { block(self) } else { Ok(self) }
    }

    fn try_ite(
        self,
        condition: bool,
        t_block: impl FnOnce(InitArgsBuilder<'a>) -> Result<InitArgsBuilder<'a>>,
        f_block: impl FnOnce(InitArgsBuilder<'a>) -> Result<InitArgsBuilder<'a>>,
    ) -> Result<Self> {
        if condition { t_block(self) } else { f_block(self) }
    }

    fn try_optional_block<T>(
        self,
        opt: Option<T>,
        block: impl FnOnce(InitArgsBuilder<'a>, &T) -> Result<InitArgsBuilder<'a>>,
    ) -> Result<Self> {
        match opt {
            Some(t) => block(self, &t),
            None => Ok(self),
        }
    }

    fn try_sysprop(self, key: &str, flag: &str, default: Option<&str>) -> Result<Self> {
        match system_properties::read(key)?.or(default.map(|s| s.to_owned())) {
            Some(val) => Ok(self.option(format!("{flag}{val}"))),
            None => Ok(self),
        }
    }

    fn try_scoped_sysprop(self, scope: PropertyScope, key: &str, flag: &str) -> Result<Self> {
        match system_properties::read(key)? {
            Some(val) if !val.is_empty() => Ok(self.option(scope).option(format!("{flag}{val}"))),
            _ => Ok(self),
        }
    }

    fn try_scoped_runtime_sysprop(
        self,
        scope: PropertyScope,
        key: &str,
        flag: &str,
    ) -> Result<Self> {
        match system_properties::read(key)? {
            Some(val) if !val.is_empty() => Ok(self
                .option(scope)
                .option("--runtime-arg")
                .option(scope)
                .option(format!("{flag}{val}"))),
            _ => Ok(self),
        }
    }

    fn try_extra_opts(self, scope: Option<PropertyScope>, key: &str) -> Result<Self> {
        match system_properties::read(key)? {
            Some(val) if !val.is_empty() => Ok(val
                .split_whitespace()
                .fold(self, |b, token| b.optional(scope).option(token.to_owned()))),
            _ => Ok(self),
        }
    }
}
