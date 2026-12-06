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

//! Option marshalling for the JVM.

use jni::{InitArgs, InitArgsBuilder, JNIVersion};
use rustutils::android::system_properties;

use crate::{
    Error,
    arguments_builder::{InitArgsBuilderExt, PropertyScope as PS, Result},
};

/// Target CPU instruction set architecture string used by `dex2oat`.
const ABI_STRING: &str = if cfg!(target_arch = "aarch64") {
    "arm64"
} else if cfg!(target_arch = "arm") {
    "arm"
} else if cfg!(target_arch = "x86_64") {
    "x86_64"
} else if cfg!(target_arch = "x86") {
    "x86"
} else if cfg!(target_arch = "riscv64") {
    "riscv64"
} else {
    panic!("Unsupported target architecture")
};

/// Android System Property key to determine the device's supported ABI list.
const CPU_ABILIST_SYSPROP_NAME: &str = if cfg!(target_pointer_width = "64") {
    "ro.product.cpu.abilist64"
} else {
    "ro.product.cpu.abilist32"
};

/// Execution mode for Dalvik/ART virtual machine (`int:portable`, `int:fast`, `int:jit`).
#[derive(Clone, Copy, Debug)]
enum ExecutionMode {
    Default,
    IntPortable,
    IntFast,
    JitCompiler,
}

impl ExecutionMode {
    fn as_flag(&self) -> Option<&'static str> {
        match self {
            ExecutionMode::Default => None,
            ExecutionMode::IntPortable => Some("-Xint:portable"),
            ExecutionMode::IntFast => Some("-Xint:fast"),
            ExecutionMode::JitCompiler => Some("-Xint:jit"),
        }
    }
}

impl<T: AsRef<str>> From<T> for ExecutionMode {
    fn from(s: T) -> Self {
        match s.as_ref() {
            "int:portable" => ExecutionMode::IntPortable,
            "int:fast" => ExecutionMode::IntFast,
            "int:jit" => ExecutionMode::JitCompiler,
            _ => ExecutionMode::Default,
        }
    }
}

/// The runtime configuration profile for the JVM
#[derive(Clone, Copy, Debug)]
#[allow(unused)]
pub(crate) enum RuntimeMode {
    /// Run as a standalone process
    Standalone,
    /// Run as a process-server
    Server,
    /// Run as a process-server and the root of the Android process tree
    InitServer,
}

impl RuntimeMode {
    /// Initialize the runtime to act as a process-server and the root of the
    /// Android process tree.
    fn is_init_server(&self) -> bool {
        matches!(self, RuntimeMode::InitServer)
    }

    /// Initialize the runtime to act as a process-server.
    fn is_server(&self) -> bool {
        matches!(self, RuntimeMode::Server | RuntimeMode::InitServer)
    }

    /// Initialize the runtime to run a standalone process.
    // Retained for completeness.
    #[allow(unused)]
    fn is_standalone(&self) -> bool {
        matches!(self, RuntimeMode::Standalone)
    }
}

/// Constructs the [`InitArgs`] for starting the Java Virtual Machine (`Dalvik/ART`).
#[allow(unused)]
pub(crate) fn build_jvm_args<'a>(mode: RuntimeMode) -> Result<InitArgs<'a>> {
    let profile_boot_class_path = resolve_config_bool(
        aconfig::NAMESPACE_RNB,
        "profilebootclasspath",
        "dalvik.vm.profilebootclasspath",
        false,
    )?;

    InitArgsBuilder::new()
        .version(JNIVersion::V1_4)
        // =======================
        // Basic VM Configurations
        // =======================
        .cond_option(mode.is_init_server(), "-Xprimaryzygote")
        .try_optional_block(system_properties::read("dalvik.vm.execution-mode")?, |b, mode| {
            Ok(b.optional(ExecutionMode::from(mode).as_flag()))
        })?
        .option(format!(
            "--cpu-abilist={}",
            system_properties::read(CPU_ABILIST_SYSPROP_NAME)?
                .filter(|s| !s.is_empty())
                .ok_or_else(|| Error::MissingProperty(CPU_ABILIST_SYSPROP_NAME.to_owned()))?
        ))
        // Set the properties for locale
        .option(format!("-Duser.locale={}", read_locale()?))
        // Retrieve the build fingerprint and provide it to the runtime. That
        // way, ANR dumps will contain the fingerprint and can be parsed.
        //
        // Fingerprints are potentially longer than PROPERTY_VALUE_MAX, so
        // parseRuntimeOption() cannot be used here.
        .try_sysprop("ro.build.fingerprint", "-Xfingerprint:", None)?
        // Dalvik-cache pruning counter
        .try_sysprop("dalvik.vm.zygote.max-boot-retry", "-Xzygote-max-boot-retry=", None)?
        // If set, the property below can be used to enable core platform API violation reporting.
        .try_sysprop(
            "persist.debug.dalvik.vm.core_platform_api_policy",
            "-Xcore-platform-api-policy:",
            None,
        )?
        // Native bridge library. "0" means that native bridge is disabled.
        //
        // Note: bridging is only enabled for the zygote. Other runs of
        //       app_process may not have the permissions to mount etc.
        .try_optional_block(system_properties::read("ro.dalvik.vm.native.bridge")?, |b, val| {
            match val.as_str() {
                "" | "0" => Ok(b),
                val => Ok(b.option(format!("-XX:NativeBridge={val}"))),
            }
        })?
        .cond_option(
            !system_properties::read_bool("odsign.verification.success", false)?,
            "-Xdeny-art-apex-data-files",
        )
        // ===============================
        // Debugging, Tracing, & Profiling
        // ===============================
        .cond_option(system_properties::read_bool("dalvik.vm.checkjni", false)?, "-Xcheck:jni")
        .try_sysprop("dalvik.vm.jniopts", "-Xjniopts:", None)?
        // TODO: Add the exit, vprintf, and sensitiveThread callbacks
        .option("-verbose:gc")
        // On Android, we always want to allow loading the PerfettoHprof plugin.
        // Even with this option set, we will still only actually load the
        // plugin if we are on a userdebug build or the app is debuggable or
        //  profileable. This is enforced in art/runtime/runtime.cc.
        //
        // We want to be able to disable this, because this does not work on
        // host, and we do not want to enable it in tests.
        .try_sysprop("dalvik.vm.perfetto_hprof", "-XX:PerfettoHprof=", Some("true"))?
        // Enable PerfettoJavaHeapStackProf in the zygote
        .try_sysprop("dalvik.vm.perfetto_javaheap", "-XX:PerfettoJavaHeapStackProf=", Some("true"))?
        // Enable debugging only for apps forked from zygote.
        .try_cond(mode.is_server(), |b| {
            // Set the JDWP provider and required arguments. By default let the
            // runtime choose how JDWP is implemented. When this is not set the
            // runtime defaults to not allowing JDWP.
            b.option("-XjdwpOptions:suspend=n,server=y")
                .try_sysprop("dalvik.vm.jdwp-provider", "-XjdwpProvider:", Some("default"))?
                // Only pass an explicit opaque-jni-ids to apps forked from a Zygote.
                .try_sysprop("dalvik.vm.opaque-jni-ids", "-Xopaque-jni-ids:", Some("swapable"))
        })?
        // Trace files are stored in /data/misc/trace, which is writable only
        // in debugging mode.
        .try_cond(
            system_properties::read_bool("ro.debuggable", false)?
                && system_properties::read_bool("dalvik.vm.method-trace", false)?,
            |b| {
                Ok(b.option("-Xmethod-trace")
                    .try_sysprop("dalvik.vm.method-trace-file", "-Xmethod-trace-file:", None)?
                    // Property key is intentionally missing the 'e' from "size".
                    .try_sysprop(
                        "dalvik.vm.method-trace-file-siz",
                        "-Xmethod-trace-file-size:",
                        None,
                    )?
                    .cond_options(
                        system_properties::read_bool("dalvik.vm.method-trace-stream", false)?,
                        &["-Xmethod-trace-stream"],
                    ))
            },
        )?
        .cond_option(
            aconfig::read_bool(aconfig::NAMESPACE_RNB, "disable_lock_profiling").unwrap_or(false),
            "-Xlockprofthreshold:0",
        )
        .try_sysprop("dalvik.vm.lockprof.threshold", "-Xlockprofthreshold:", None)?
        // =============================
        // Runtime Memory, GC & Timeouts
        // =============================
        //
        // The default starting and maximum size of the heap.  Larger values
        // should be specified in a product property override.
        //
        .try_sysprop("dalvik.vm.heapstartsize", "-Xms", Some("4m"))?
        .try_sysprop("dalvik.vm.heapsize", "-Xmx", Some("16m"))?
        .try_sysprop("dalvik.vm.heapgrowthlimit", "-XX:HeapGrowthLimit=", None)?
        .try_sysprop("dalvik.vm.heapminfree", "-XX:HeapMinFree=", None)?
        .try_sysprop("dalvik.vm.heapmaxfree", "-XX:HeapMaxFree=", None)?
        .try_sysprop("dalvik.vm.heaptargetutilization", "-XX:HeapTargetUtilization=", None)?
        .try_sysprop(
            "dalvik.vm.enable_time_based_gc_trigger",
            "-XX:EnableTimeBasedGcTrigger=",
            None,
        )?
        .try_sysprop("dalvik.vm.heap-memory-gc-cost-factor", "-XX:HeapMemoryGcCostFactor=", None)?
        // Foreground heap growth multiplier option
        .try_sysprop(
            "dalvik.vm.foreground-heap-growth-multiplier",
            "-XX:ForegroundHeapGrowthMultiplier=",
            None,
        )?
        // Garbage-collection related options
        .try_sysprop("dalvik.vm.gctype", "-Xgc:", None)?
        // If it set, honor the "enable_generational_cc" device configuration;
        // otherwise, let the runtime use its default behavior.
        .optional_block(
            aconfig::read_bool(aconfig::NAMESPACE_RNB, "enable_generational_cc"),
            |b, &enabled| {
                b.ite_options(enabled, &["-Xgc:generational_cc"], &["-Xgc:nogenerational_cc"])
            },
        )
        .try_sysprop("dalvik.vm.backgroundgctype", "-XX:BackgroundGC=", None)?
        .cond_option(system_properties::read_bool("ro.config.low_ram", false)?, "-XX:LowMemoryMode")
        //
        // Finalizer and thread suspend timeouts
        //
        .try_sysprop("dalvik.vm.finalizer-timeout-ms", "-XX:FinalizerTimeoutMs=", None)?
        .try_sysprop("dalvik.vm.thread-suspend-timeout-ms", "-XX:ThreadSuspendTimeout=", None)?
        // ===================
        // JIT & AOT Profiling
        // ===================
        .try_sysprop("dalvik.vm.usejit", "-Xusejit:", None)?
        .try_sysprop("dalvik.vm.jitmaxsize", "-Xjitmaxsize:", None)?
        .try_sysprop("dalvik.vm.jitinitialsize", "-Xjitinitialsize:", None)?
        .try_sysprop("dalvik.vm.jitthreshold", "-Xjitthreshold:", None)?
        .try_sysprop("dalvik.vm.jitpthreadpriority", "-Xjitpthreadpriority:", None)?
        .option("-Xjitsaveprofilinginfo")
        .try_sysprop("dalvik.vm.jitprithreadweight", "-Xjitprithreadweight:", None)?
        .try_sysprop("dalvik.vm.jittransitionweight", "-Xjittransitionweight:", None)?
        .cond_options(
            profile_boot_class_path,
            &[
                PS::FLAG_COMPILER,
                "--count-hotness-in-compiled-code",
                "-Xps-profile-boot-class-path",
                "-Xps-profile-aot-code",
                "-Xjitsaveprofilinginfo",
            ],
        )
        .try_ite(
            profile_boot_class_path
                || aconfig::read_bool(aconfig::NAMESPACE_RNB, "enable_apex_image").unwrap_or(false),
            |b| Ok(b.option("-Xforcejitzygote")),
            |b| b.try_sysprop("dalvik.vm.boot-image", "-Ximage:", None),
        )?
        .try_sysprop(
            "dalvik.vm.hot-startup-method-samples",
            "-Xps-hot-startup-method-samples:",
            None,
        )?
        .try_sysprop(
            "dalvik.vm.ps-resolved-classes-delay-ms",
            "-Xps-save-resolved-classes-delay-ms:",
            None,
        )?
        .try_sysprop("dalvik.vm.ps-min-save-period-ms", "-Xps-min-save-period-ms:", None)?
        .try_sysprop("dalvik.vm.ps-min-first-save-ms", "-Xps-min-first-save-ms:", None)?
        .try_sysprop("dalvik.vm.ps-inline-cache-threshold", "-Xps-inline-cache-threshold:", None)?
        //
        // Use default platform configuration as limits for madvising, when no
        // properties are specified.
        //
        .try_sysprop("dalvik.vm.madvise.vdexfile.size", "-XMadviseWillNeedVdexFileSize:", None)?
        .try_sysprop("dalvik.vm.madvise.odexfile.size", "-XMadviseWillNeedOdexFileSize:", None)?
        // ================
        // Compiler Options
        // ================
        //
        // Extra options for JIT
        //
        .try_scoped_sysprop(PS::Compiler, "dalvik.vm.dex2oat-filter", "--compiler-filter=")?
        .try_scoped_sysprop(PS::Compiler, "dalvik.vm.dex2oat-threads", "-j")?
        .try_scoped_sysprop(PS::Compiler, "dalvik.vm.dex2oat-cpu-set", "--cpu-set=")?
        .try_scoped_sysprop(PS::Compiler, "dalvik.vm.huge-method-max", "--huge-method-max=")?
        //
        // Extra options for inliner tuning
        //
        .try_scoped_sysprop(
            PS::Compiler,
            "dalvik.vm.inline-max-code-units",
            "--inline-max-code-units=",
        )?
        .try_scoped_sysprop(
            PS::Compiler,
            "dalvik.vm.inline-max-total-instructions",
            "--inline-max-total-instructions=",
        )?
        .try_scoped_sysprop(
            PS::Compiler,
            "dalvik.vm.inline-max-instructions-for-small-method",
            "--inline-max-instructions-for-small-method=",
        )?
        .try_scoped_sysprop(
            PS::Compiler,
            "dalvik.vm.inline-max-cumulated-dex-registers",
            "--inline-max-cumulated-dex-registers=",
        )?
        .try_scoped_sysprop(
            PS::Compiler,
            "dalvik.vm.inline-max-recursive-calls",
            "--inline-max-recursive-calls=",
        )?
        .try_scoped_sysprop(
            PS::Compiler,
            &format!("dalvik.vm.isa.{ABI_STRING}.variant"),
            "--instruction-set-variant=",
        )?
        .try_scoped_sysprop(
            PS::Compiler,
            &format!("dalvik.vm.isa.{ABI_STRING}.features"),
            "--instruction-set-features=",
        )?
        // When running with debug.generate-debug-info, add
        // `--generate-debug-info to the compiler` options so that both JITted
        // code and the boot image, if it is compiled on device, will include
        // native debugging information.
        .cond_options(
            system_properties::read_bool("debug.generate-debug-info", false)?,
            &[
                PS::FLAG_COMPILER,
                "--generate-debug-info",
                PS::FLAG_IMAGE_COMPILER,
                "--generate-debug-info",
            ],
        )
        // The mini-debug-info makes it possible to backtrace through compiled code.
        .cond_options(
            system_properties::read_bool("dalvik.vm.minidebuginfo", false)?,
            &[
                PS::FLAG_COMPILER,
                "--generate-mini-debug-info",
                PS::FLAG_IMAGE_COMPILER,
                "--generate-mini-debug-info",
            ],
        )
        .try_extra_opts(Some(PS::Compiler), "dalvik.vm.dex2oat-flags")?
        // ======================
        // Image Compiler Options
        // ======================
        //
        // Boot image generation options
        //
        .try_scoped_runtime_sysprop(PS::ImageCompiler, "dalvik.vm.image-dex2oat-Xms", "-Xms")?
        .try_scoped_runtime_sysprop(PS::ImageCompiler, "dalvik.vm.image-dex2oat-Xmx", "-Xmx")?
        .try_scoped_sysprop(
            PS::ImageCompiler,
            "dalvik.vm.image-dex2oat-filter",
            "--compiler-filter=",
        )?
        .block(|b| {
            // If there are dirty-image-objects files, push the appropriate
            // arguments.  The arguments are stored with their flags to avoid
            // allocating the concatonated strings in the heap.
            [
                "--dirty-image-objects=/apex/com.android.art/etc/dirty-image-objects",
                "--dirty-image-objects=/system/etc/dirty-image-objects",
            ]
            .iter()
            .flat_map(|option| option.find('/').map(|idx| (option, idx)))
            .filter(|(option, idx)| std::path::Path::new(&option[*idx..]).is_file())
            .fold(b, |b, (option, _)| b.option(PS::ImageCompiler).option(*option))
        })
        .try_scoped_sysprop(PS::ImageCompiler, "dalvik.vm.image-dex2oat-threads", "-j")?
        .try_scoped_sysprop(PS::ImageCompiler, "dalvik.vm.image-dex2oat-cpu-set", "--cpu-set=")?
        //
        // The runtime may compile a boot image, when necessary, not using
        // installd. Thus, we need to pass the instruction-set-features/variant
        // as an image-compiler-option.
        // Note: It is OK to reuse the buffer, as the values are exactly the
        //       same between:
        //  * compiler-option, used for runtime compilation (DexClassLoader)
        //  * image-compiler-option, used for boot-image compilation on device
        //
        .try_scoped_sysprop(
            PS::ImageCompiler,
            &format!("dalvik.vm.isa.{ABI_STRING}.variant"),
            "--instruction-set-variant=",
        )?
        .try_scoped_sysprop(
            PS::ImageCompiler,
            &format!("dalvik.vm.isa.{ABI_STRING}.features"),
            "--instruction-set-features=",
        )?
        .try_extra_opts(Some(PS::ImageCompiler), "dalvik.vm.image-dex2oat-flags")?
        // =============
        // Extra Options
        // =============
        //
        // Parse this late so it overrides others
        //
        .try_extra_opts(None, "dalvik.vm.extra-opts")?
        .build()
        .map_err(Error::from)
}

/// Reads and constructs the Android locale string from system properties.
fn read_locale() -> Result<String> {
    if let Some(locale) = system_properties::read("persist.sys.locale")? {
        if !locale.is_empty() {
            return Ok(locale);
        }
    }
    if let Some(language) = system_properties::read("persist.sys.language")? {
        if !language.is_empty() {
            let country = system_properties::read("persist.sys.country")?.unwrap_or_default();
            let variant = system_properties::read("persist.sys.localevar")?.unwrap_or_default();
            let mut out = language;
            if !country.is_empty() {
                out.push('-');
                out.push_str(&country);
            }
            if !variant.is_empty() {
                out.push('-');
                out.push_str(&variant);
            }
            return Ok(out);
        }
    }
    if let Some(product_locale) = system_properties::read("ro.product.locale")? {
        if !product_locale.is_empty() {
            return Ok(product_locale);
        }
    }
    let product_language =
        system_properties::read("ro.product.locale.language")?.unwrap_or_else(|| "en".to_owned());
    let product_region =
        system_properties::read("ro.product.locale.region")?.unwrap_or_else(|| "US".to_owned());
    Ok(format!("{product_language}-{product_region}"))
}

/// Resolves a boolean configuration option by checking an aconfig flag first,
/// falling back to a system property if the flag is not present.
fn resolve_config_bool(
    aconfig_namespace: &str,
    aconfig_key: &str,
    system_property_key: &str,
    default: bool,
) -> Result<bool> {
    Ok(aconfig::read_bool(aconfig_namespace, aconfig_key)
        .map_or_else(|| system_properties::read_bool(system_property_key, default), Ok)?)
}

/// Wrappers for AConfig related data and functions
mod aconfig {
    pub(crate) const NAMESPACE_RNB: &str = "runtime_native_boot";

    pub(crate) fn read_bool(namespace: &str, key: &str) -> Option<bool> {
        rustutils::android::system_properties::parse_bool(&flags_rust::GetServerConfigurableFlag(
            namespace, key, "",
        ))
    }
}
