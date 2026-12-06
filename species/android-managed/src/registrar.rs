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

//! Functionality for global JNI function registration.

use core::ffi::c_int;

use jni_sys::JNIEnv;
use thiserror::Error;

#[derive(Error, Debug)]
#[error("JNI registration function failed")]
#[cfg(not(debug_assertions))]
pub(crate) struct Error;

#[derive(Error, Debug)]
#[error("JNI registration function failed: {0}")]
#[cfg(debug_assertions)]
pub(crate) struct Error(&'static str);

/// Bookkeeping struct for JNI registration functions
struct RegJNIRec {
    /// Pointer to the JNI registration function.
    proc: unsafe extern "C" fn(*mut JNIEnv) -> c_int,
    /// Name of the registration function.
    #[cfg(debug_assertions)]
    name: &'static str,
}

/// Automatically copy the registration function name into a [`RegJNIRec`]
/// struct.
macro_rules! reg_jni {
    ($name:ident) => {{
        $crate::registrar::RegJNIRec {
            proc: self::inner::$name,
            #[cfg(debug_assertions)]
            name: ::core::stringify!($name),
        }
    }};
}

#[allow(unused)]
const JNI_REGISTRY_FUNCTIONS: &[RegJNIRec] = &[
    reg_jni!(register_core_jni_helpers),
    reg_jni!(register_com_android_internal_os_ApplicationSharedMemory),
    reg_jni!(register_com_android_internal_os_RuntimeInit),
    reg_jni!(register_com_android_internal_os_ZygoteInit_nativeZygoteInit),
    reg_jni!(register_android_os_SystemClock),
    reg_jni!(register_android_util_CharsetUtils),
    reg_jni!(register_android_util_EventLog),
    reg_jni!(register_android_util_Log),
    reg_jni!(register_android_util_MemoryIntArray),
    reg_jni!(register_android_app_admin_SecurityLog),
    reg_jni!(register_android_content_AssetManager),
    reg_jni!(register_android_content_StringBlock),
    reg_jni!(register_android_content_XmlBlock),
    reg_jni!(register_android_content_res_ApkAssets),
    reg_jni!(register_android_content_res_CameraCompatibilityInfo),
    reg_jni!(register_android_content_res_ResourceTimer),
    reg_jni!(register_android_text_AndroidCharacter),
    reg_jni!(register_android_text_Hyphenator),
    reg_jni!(register_android_view_InputDevice),
    reg_jni!(register_android_view_KeyCharacterMap),
    reg_jni!(register_android_os_Process),
    reg_jni!(register_android_os_SystemProperties),
    reg_jni!(register_android_os_Binder),
    reg_jni!(register_android_os_Parcel),
    reg_jni!(register_android_os_PerformanceHintManager),
    reg_jni!(register_android_os_HidlMemory),
    reg_jni!(register_android_os_HidlSupport),
    reg_jni!(register_android_os_HwBinder),
    reg_jni!(register_android_os_HwBlob),
    reg_jni!(register_android_os_HwParcel),
    reg_jni!(register_android_os_HwRemoteBinder),
    reg_jni!(register_android_os_NativeHandle),
    reg_jni!(register_android_os_ServiceManager),
    reg_jni!(register_android_os_ServiceManagerNative),
    reg_jni!(register_android_os_storage_StorageManager),
    reg_jni!(register_android_service_DataLoaderService),
    reg_jni!(register_android_view_DisplayEventReceiver),
    reg_jni!(register_android_view_contentcapture_ContentCaptureNativeHelpers),
    reg_jni!(register_android_view_Surface),
    reg_jni!(register_android_view_SurfaceControl),
    reg_jni!(register_android_view_SurfaceControlActivePictureListener),
    reg_jni!(register_android_view_SurfaceControlHdrLayerInfoListener),
    reg_jni!(register_android_view_SurfaceSession),
    reg_jni!(register_android_view_InputApplicationHandle),
    // This must be called after register_android_view_SurfaceControl since it has a dependency
    // on the Java SurfaceControl object that references a native resource via static request.
    reg_jni!(register_android_view_InputWindowHandle),
    reg_jni!(register_android_view_CompositionSamplingListener),
    reg_jni!(register_android_view_TextureView),
    reg_jni!(register_android_view_TunnelModeEnabledListener),
    reg_jni!(register_com_google_android_gles_jni_EGLImpl),
    reg_jni!(register_com_google_android_gles_jni_GLImpl),
    reg_jni!(register_android_opengl_jni_EGL14),
    reg_jni!(register_android_opengl_jni_EGL15),
    reg_jni!(register_android_opengl_jni_EGLExt),
    reg_jni!(register_android_opengl_jni_GLES10),
    reg_jni!(register_android_opengl_jni_GLES10Ext),
    reg_jni!(register_android_opengl_jni_GLES11),
    reg_jni!(register_android_opengl_jni_GLES11Ext),
    reg_jni!(register_android_opengl_jni_GLES20),
    reg_jni!(register_android_opengl_jni_GLES30),
    reg_jni!(register_android_opengl_jni_GLES31),
    reg_jni!(register_android_opengl_jni_GLES31Ext),
    reg_jni!(register_android_opengl_jni_GLES32),
    reg_jni!(register_android_graphics_classes),
    reg_jni!(register_android_graphics_BLASTBufferQueue),
    reg_jni!(register_android_graphics_GraphicBuffer),
    reg_jni!(register_android_graphics_GraphicsStatsService),
    reg_jni!(register_android_graphics_SurfaceTexture),
    reg_jni!(register_android_database_CursorWindow),
    reg_jni!(register_android_database_SQLiteConnection),
    reg_jni!(register_android_database_SQLiteGlobal),
    reg_jni!(register_android_database_SQLiteDebug),
    reg_jni!(register_android_database_SQLiteRawStatement),
    reg_jni!(register_android_os_Debug),
    reg_jni!(register_android_os_FileObserver),
    reg_jni!(register_android_os_GraphicsEnvironment),
    reg_jni!(register_android_os_MessageQueue),
    reg_jni!(register_android_os_SELinux),
    reg_jni!(register_android_os_Trace),
    reg_jni!(register_android_os_UEventObserver),
    reg_jni!(register_android_net_LocalSocketImpl),
    reg_jni!(register_android_os_MemoryFile),
    reg_jni!(register_android_os_SharedMemory),
    reg_jni!(register_android_os_NativeZygoteProcess),
    reg_jni!(register_android_os_incremental_IncrementalManager),
    reg_jni!(register_com_android_internal_content_om_OverlayConfig),
    reg_jni!(register_com_android_internal_content_om_OverlayManagerImpl),
    reg_jni!(register_com_android_internal_net_NetworkUtilsInternal),
    reg_jni!(register_com_android_internal_os_ClassLoaderFactory),
    reg_jni!(register_com_android_internal_os_DebugStore),
    reg_jni!(register_com_android_internal_os_LongArrayMultiStateCounter),
    reg_jni!(register_com_android_internal_os_LongMultiStateCounter),
    reg_jni!(register_com_android_internal_os_Zygote),
    reg_jni!(register_com_android_internal_os_ZygoteCommandBuffer),
    reg_jni!(register_com_android_internal_os_ZygoteInit),
    reg_jni!(register_com_android_internal_security_VerityUtils),
    reg_jni!(register_com_android_internal_util_ArrayUtils),
    reg_jni!(register_com_android_internal_util_VirtualRefBasePtr),
    reg_jni!(register_android_hardware_Camera),
    reg_jni!(register_android_hardware_camera2_CameraMetadata),
    reg_jni!(register_android_hardware_camera2_CameraDevice),
    reg_jni!(register_android_hardware_camera2_DngCreator),
    reg_jni!(register_android_hardware_camera2_impl_CameraExtensionJpegProcessor),
    reg_jni!(register_android_hardware_camera2_utils_SurfaceUtils),
    reg_jni!(register_android_hardware_display_DisplayManagerGlobal),
    reg_jni!(register_android_hardware_HardwareBuffer),
    reg_jni!(register_android_hardware_HubEndpoint),
    reg_jni!(register_android_hardware_OverlayProperties),
    reg_jni!(register_android_hardware_SensorManager),
    reg_jni!(register_android_hardware_SerialPort),
    reg_jni!(register_android_hardware_SyncFence),
    reg_jni!(register_android_hardware_UsbDevice),
    reg_jni!(register_android_hardware_UsbDeviceConnection),
    reg_jni!(register_android_hardware_UsbRequest),
    reg_jni!(register_android_hardware_location_ActivityRecognitionHardware),
    reg_jni!(register_android_media_AudioDeviceAttributes),
    reg_jni!(register_android_media_AudioEffectDescriptor),
    reg_jni!(register_android_media_AudioSystem),
    reg_jni!(register_android_media_AudioRecord),
    reg_jni!(register_android_media_AudioTrack),
    reg_jni!(register_android_media_AudioAttributes),
    reg_jni!(register_android_media_AudioProductStrategies),
    reg_jni!(register_android_media_AudioVolumeGroups),
    reg_jni!(register_android_media_ImageReader),
    reg_jni!(register_android_media_ImageWriter),
    reg_jni!(register_android_media_MediaMetrics),
    reg_jni!(register_android_media_MicrophoneInfo),
    reg_jni!(register_android_media_PublicFormatUtils),
    reg_jni!(register_android_media_RemoteDisplay),
    reg_jni!(register_android_media_ToneGenerator),
    reg_jni!(register_android_media_audio_common_AidlConversion),
    reg_jni!(register_android_media_midi),
    reg_jni!(register_android_opengl_classes),
    reg_jni!(register_android_ddm_DdmHandleNativeHeap),
    reg_jni!(register_android_backup_BackupDataInput),
    reg_jni!(register_android_backup_BackupDataOutput),
    reg_jni!(register_android_backup_FileBackupHelperBase),
    reg_jni!(register_android_backup_BackupHelperDispatcher),
    reg_jni!(register_android_app_backup_FullBackup),
    reg_jni!(register_android_app_Activity),
    reg_jni!(register_android_app_ActivityThread),
    reg_jni!(register_android_app_NativeActivity),
    reg_jni!(register_android_app_PropertyInvalidatedCache),
    reg_jni!(register_android_util_jar_StrictJarFile),
    reg_jni!(register_android_view_InputChannel),
    reg_jni!(register_android_view_InputEventReceiver),
    reg_jni!(register_android_view_InputEventSender),
    reg_jni!(register_android_view_InputQueue),
    reg_jni!(register_android_view_KeyEvent),
    reg_jni!(register_android_view_MotionEvent),
    reg_jni!(register_android_view_MotionPredictor),
    reg_jni!(register_android_view_PointerIcon),
    reg_jni!(register_android_view_VelocityTracker),
    reg_jni!(register_android_view_VerifiedKeyEvent),
    reg_jni!(register_android_view_VerifiedMotionEvent),
    reg_jni!(register_android_content_res_ObbScanner),
    reg_jni!(register_android_content_res_Configuration),
    reg_jni!(register_android_animation_PropertyValuesHolder),
    reg_jni!(register_android_security_Scrypt),
    reg_jni!(register_com_android_internal_content_F2fsUtils),
    reg_jni!(register_com_android_internal_content_NativeLibraryHelper),
    reg_jni!(register_com_android_internal_os_FuseAppLoop),
    reg_jni!(register_com_android_internal_os_KernelAllocationStats),
    reg_jni!(register_com_android_internal_os_KernelCpuBpfTracking),
    #[cfg(target_arch = "x86_64")]
    reg_jni!(register_com_android_internal_os_KernelCpuCyclePerUidBpf),
    reg_jni!(register_com_android_internal_os_KernelCpuTotalBpfMapReader),
    reg_jni!(register_com_android_internal_os_KernelCpuUidBpfMapReader),
    reg_jni!(register_com_android_internal_os_KernelSingleProcessCpuThreadReader),
    reg_jni!(register_com_android_internal_os_KernelSingleUidTimeReader),
    reg_jni!(register_android_window_WindowInfosListener),
    reg_jni!(register_android_window_ScreenCapture),
    reg_jni!(register_jni_common),
    reg_jni!(register_android_tracing_PerfettoDataSource),
    reg_jni!(register_android_tracing_PerfettoDataSourceInstance),
    reg_jni!(register_android_tracing_PerfettoProducer),
    reg_jni!(register_android_window_InputTransferToken),
    reg_jni!(register_android_view_WindowManagerGlobal),
];

#[allow(unused)]
pub(crate) fn register_jni_functions(env: &mut JNIEnv) -> Result<(), Error> {
    for record in JNI_REGISTRY_FUNCTIONS {
        // SAFETY: JNI registration functions should only call
        //         jniRegisterNativeMethods.  Their safety preconditions are
        //         met by providing them a pointer to a valid JNIEnv object.
        let result = unsafe { (record.proc)(env) };
        if result < 0 {
            #[cfg(not(debug_assertions))]
            return Err(Error {});

            #[cfg(debug_assertions)]
            return Err(Error(record.name));
        }
    }

    Ok(())
}

#[allow(unused)]
mod inner {
    use core::ffi::c_int;

    use jni_sys::JNIEnv;

    #[allow(non_snake_case)]
    pub(crate) unsafe extern "C" fn register_com_android_internal_os_RuntimeInit(
        env: *mut JNIEnv,
    ) -> c_int {
        todo!(
            "Define and register com_android_internal_os_RuntimeInit_nativeFinishInit and com_android_internal_os_RuntimeInit_nativeSetExitWithoutCleanup"
        );
    }

    #[allow(non_snake_case)]
    pub(crate) unsafe extern "C" fn register_com_android_internal_os_ZygoteInit_nativeZygoteInit(
        env: *mut JNIEnv,
    ) -> c_int {
        todo!("Define and register com_android_internal_os_ZygoteInit_nativeZygoteInit");
    }

    // These functions are responsible for registering platform JNI functions
    // with the Android Runtime.  This list is currently a copy of the one
    // defined in `frameworks/base/core/jni/AndroidRuntime.cpp`, and must be
    // kept in sync.
    unsafe extern "C" {
        pub(crate) unsafe fn register_android_os_Binder(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_os_Process(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_graphics_GraphicBuffer(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_com_google_android_gles_jni_EGLImpl(
            env: *mut JNIEnv,
        ) -> c_int;
        pub(crate) unsafe fn register_com_google_android_gles_jni_GLImpl(env: *mut JNIEnv)
        -> c_int;
        pub(crate) unsafe fn register_android_graphics_classes(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_graphics_GraphicsStatsService(
            env: *mut JNIEnv,
        ) -> c_int;
        pub(crate) unsafe fn register_android_opengl_jni_EGL14(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_opengl_jni_EGL15(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_opengl_jni_EGLExt(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_opengl_jni_GLES10(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_opengl_jni_GLES10Ext(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_opengl_jni_GLES11(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_opengl_jni_GLES11Ext(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_opengl_jni_GLES20(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_opengl_jni_GLES30(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_opengl_jni_GLES31(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_opengl_jni_GLES31Ext(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_opengl_jni_GLES32(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_hardware_Camera(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_hardware_camera2_CameraMetadata(
            env: *mut JNIEnv,
        ) -> c_int;
        pub(crate) unsafe fn register_android_hardware_camera2_CameraDevice(
            env: *mut JNIEnv,
        ) -> c_int;
        pub(crate) unsafe fn register_android_hardware_camera2_DngCreator(
            env: *mut JNIEnv,
        ) -> c_int;
        pub(crate) unsafe fn register_android_hardware_camera2_impl_CameraExtensionJpegProcessor(
            env: *mut JNIEnv,
        ) -> c_int;
        pub(crate) unsafe fn register_android_hardware_camera2_utils_SurfaceUtils(
            env: *mut JNIEnv,
        ) -> c_int;
        pub(crate) unsafe fn register_android_hardware_display_DisplayManagerGlobal(
            env: *mut JNIEnv,
        ) -> c_int;
        pub(crate) unsafe fn register_android_hardware_HardwareBuffer(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_hardware_HubEndpoint(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_hardware_OverlayProperties(env: *mut JNIEnv)
        -> c_int;
        pub(crate) unsafe fn register_android_hardware_SensorManager(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_hardware_SerialPort(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_hardware_SyncFence(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_hardware_UsbDevice(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_hardware_UsbDeviceConnection(
            env: *mut JNIEnv,
        ) -> c_int;
        pub(crate) unsafe fn register_android_hardware_UsbRequest(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_hardware_location_ActivityRecognitionHardware(
            env: *mut JNIEnv,
        ) -> c_int;
        pub(crate) unsafe fn register_android_media_AudioDeviceAttributes(
            env: *mut JNIEnv,
        ) -> c_int;
        pub(crate) unsafe fn register_android_media_AudioEffectDescriptor(
            env: *mut JNIEnv,
        ) -> c_int;
        pub(crate) unsafe fn register_android_media_AudioRecord(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_media_AudioSystem(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_media_AudioTrack(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_media_AudioAttributes(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_media_AudioProductStrategies(
            env: *mut JNIEnv,
        ) -> c_int;
        pub(crate) unsafe fn register_android_media_AudioVolumeGroups(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_media_ImageReader(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_media_ImageWriter(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_media_MicrophoneInfo(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_media_PublicFormatUtils(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_media_ToneGenerator(env: *mut JNIEnv) -> c_int;
        pub(crate) unsafe fn register_android_media_audio_common_AidlConversion(
            env: *mut JNIEnv,
        ) -> c_int;
        pub(crate) unsafe fn register_android_media_midi(env: *mut JNIEnv) -> c_int;

        // These functions are in the `android` namespace and must have their
        // `link_name` manually mangled and specified.

        #[link_name = "_ZN7android25register_core_jni_helpersEP7_JNIEnv"]
        pub(crate) unsafe fn register_core_jni_helpers(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android38register_android_app_admin_SecurityLogEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_app_admin_SecurityLog(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android37register_android_content_AssetManagerEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_content_AssetManager(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android34register_android_util_CharsetUtilsEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_util_CharsetUtils(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android30register_android_util_EventLogEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_util_EventLog(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android25register_android_util_LogEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_util_Log(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android36register_android_util_MemoryIntArrayEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_util_MemoryIntArray(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android36register_android_content_StringBlockEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_content_StringBlock(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android33register_android_content_XmlBlockEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_content_XmlBlock(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android38register_android_content_res_ApkAssetsEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_content_res_ApkAssets(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android42register_android_content_res_ResourceTimerEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_content_res_ResourceTimer(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android42register_android_graphics_BLASTBufferQueueEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_graphics_BLASTBufferQueue(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android40register_android_graphics_SurfaceTextureEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_graphics_SurfaceTexture(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android42register_android_view_DisplayEventReceiverEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_view_DisplayEventReceiver(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android44register_android_view_InputApplicationHandleEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_view_InputApplicationHandle(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android39register_android_view_InputWindowHandleEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_view_InputWindowHandle(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android29register_android_view_SurfaceEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_view_Surface(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android36register_android_view_SurfaceControlEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_view_SurfaceControl(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android57register_android_view_SurfaceControlActivePictureListenerEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_view_SurfaceControlActivePictureListener(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android56register_android_view_SurfaceControlHdrLayerInfoListenerEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_view_SurfaceControlHdrLayerInfoListener(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android36register_android_view_SurfaceSessionEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_view_SurfaceSession(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android49register_android_view_CompositionSamplingListenerEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_view_CompositionSamplingListener(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android33register_android_view_TextureViewEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_view_TextureView(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android47register_android_view_TunnelModeEnabledListenerEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_view_TunnelModeEnabledListener(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android38register_android_database_CursorWindowEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_database_CursorWindow(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android42register_android_database_SQLiteConnectionEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_database_SQLiteConnection(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android38register_android_database_SQLiteGlobalEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_database_SQLiteGlobal(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android37register_android_database_SQLiteDebugEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_database_SQLiteDebug(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android44register_android_database_SQLiteRawStatementEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_database_SQLiteRawStatement(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android35register_android_media_MediaMetricsEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_media_MediaMetrics(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android25register_android_os_DebugEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_os_Debug(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android39register_android_os_GraphicsEnvironmentEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_os_GraphicsEnvironment(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android31register_android_os_HidlSupportEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_os_HidlSupport(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android28register_android_os_HwBinderEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_os_HwBinder(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android26register_android_os_HwBlobEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_os_HwBlob(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android28register_android_os_HwParcelEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_os_HwParcel(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android34register_android_os_HwRemoteBinderEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_os_HwRemoteBinder(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android32register_android_os_NativeHandleEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_os_NativeHandle(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android34register_android_os_ServiceManagerEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_os_ServiceManager(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android40register_android_os_ServiceManagerNativeEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_os_ServiceManagerNative(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android32register_android_os_MessageQueueEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_os_MessageQueue(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android26register_android_os_ParcelEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_os_Parcel(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android42register_android_os_PerformanceHintManagerEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_os_PerformanceHintManager(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android27register_android_os_SELinuxEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_os_SELinux(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android42register_android_os_storage_StorageManagerEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_os_storage_StorageManager(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android36register_android_os_SystemPropertiesEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_os_SystemProperties(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android31register_android_os_SystemClockEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_os_SystemClock(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android25register_android_os_TraceEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_os_Trace(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android32register_android_os_FileObserverEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_os_FileObserver(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android34register_android_os_UEventObserverEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_os_UEventObserver(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android30register_android_os_HidlMemoryEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_os_HidlMemory(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android30register_android_os_MemoryFileEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_os_MemoryFile(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android32register_android_os_SharedMemoryEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_os_SharedMemory(env: *mut JNIEnv) -> c_int;

        // TODO: Condition this on the ANDROID_NATIVE_FRAMEWORK_PROTOTYPE flag
        #[link_name = "_ZN7android39register_android_os_NativeZygoteProcessEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_os_NativeZygoteProcess(env: *mut JNIEnv) -> c_int;

        #[link_name = "_ZN7android42register_android_service_DataLoaderServiceEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_service_DataLoaderService(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android50register_android_os_incremental_IncrementalManagerEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_os_incremental_IncrementalManager(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android36register_android_net_LocalSocketImplEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_net_LocalSocketImpl(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android38register_android_text_AndroidCharacterEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_text_AndroidCharacter(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android32register_android_text_HyphenatorEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_text_Hyphenator(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android31register_android_opengl_classesEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_opengl_classes(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android40register_android_ddm_DdmHandleNativeHeapEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_ddm_DdmHandleNativeHeap(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android39register_android_backup_BackupDataInputEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_backup_BackupDataInput(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android40register_android_backup_BackupDataOutputEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_backup_BackupDataOutput(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android44register_android_backup_FileBackupHelperBaseEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_backup_FileBackupHelperBase(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android46register_android_backup_BackupHelperDispatcherEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_backup_BackupHelperDispatcher(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android38register_android_app_backup_FullBackupEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_app_backup_FullBackup(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android29register_android_app_ActivityEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_app_Activity(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android35register_android_app_ActivityThreadEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_app_ActivityThread(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android35register_android_app_NativeActivityEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_app_NativeActivity(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android45register_android_app_PropertyInvalidatedCacheEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_app_PropertyInvalidatedCache(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android36register_android_media_RemoteDisplayEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_media_RemoteDisplay(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android39register_android_util_jar_StrictJarFileEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_util_jar_StrictJarFile(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android34register_android_view_InputChannelEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_view_InputChannel(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android33register_android_view_InputDeviceEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_view_InputDevice(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android40register_android_view_InputEventReceiverEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_view_InputEventReceiver(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android38register_android_view_InputEventSenderEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_view_InputEventSender(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android32register_android_view_InputQueueEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_view_InputQueue(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android37register_android_view_KeyCharacterMapEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_view_KeyCharacterMap(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android30register_android_view_KeyEventEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_view_KeyEvent(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android33register_android_view_MotionEventEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_view_MotionEvent(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android37register_android_view_MotionPredictorEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_view_MotionPredictor(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android33register_android_view_PointerIconEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_view_PointerIcon(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android37register_android_view_VelocityTrackerEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_view_VelocityTracker(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android38register_android_view_VerifiedKeyEventEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_view_VerifiedKeyEvent(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android41register_android_view_VerifiedMotionEventEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_view_VerifiedMotionEvent(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android39register_android_content_res_ObbScannerEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_content_res_ObbScanner(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android52register_android_content_res_CameraCompatibilityInfoEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_content_res_CameraCompatibilityInfo(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android42register_android_content_res_ConfigurationEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_content_res_Configuration(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android47register_android_animation_PropertyValuesHolderEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_animation_PropertyValuesHolder(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android32register_android_security_ScryptEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_security_Scrypt(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android47register_com_android_internal_content_F2fsUtilsEP7_JNIEnv"]
        pub(crate) unsafe fn register_com_android_internal_content_F2fsUtils(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android57register_com_android_internal_content_NativeLibraryHelperEP7_JNIEnv"]
        pub(crate) unsafe fn register_com_android_internal_content_NativeLibraryHelper(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android54register_com_android_internal_content_om_OverlayConfigEP7_JNIEnv"]
        pub(crate) unsafe fn register_com_android_internal_content_om_OverlayConfig(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android59register_com_android_internal_content_om_OverlayManagerImplEP7_JNIEnv"]
        pub(crate) unsafe fn register_com_android_internal_content_om_OverlayManagerImpl(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android54register_com_android_internal_net_NetworkUtilsInternalEP7_JNIEnv"]
        pub(crate) unsafe fn register_com_android_internal_net_NetworkUtilsInternal(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android56register_com_android_internal_os_ApplicationSharedMemoryEP7_JNIEnv"]
        pub(crate) unsafe fn register_com_android_internal_os_ApplicationSharedMemory(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android51register_com_android_internal_os_ClassLoaderFactoryEP7_JNIEnv"]
        pub(crate) unsafe fn register_com_android_internal_os_ClassLoaderFactory(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android43register_com_android_internal_os_DebugStoreEP7_JNIEnv"]
        pub(crate) unsafe fn register_com_android_internal_os_DebugStore(env: *mut JNIEnv)
        -> c_int;
        #[link_name = "_ZN7android44register_com_android_internal_os_FuseAppLoopEP7_JNIEnv"]
        pub(crate) unsafe fn register_com_android_internal_os_FuseAppLoop(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android54register_com_android_internal_os_KernelAllocationStatsEP7_JNIEnv"]
        pub(crate) unsafe fn register_com_android_internal_os_KernelAllocationStats(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android53register_com_android_internal_os_KernelCpuBpfTrackingEP7_JNIEnv"]
        pub(crate) unsafe fn register_com_android_internal_os_KernelCpuBpfTracking(
            env: *mut JNIEnv,
        ) -> c_int;

        #[cfg(target_arch = "x86_64")]
        #[link_name = "_ZN7android56register_com_android_internal_os_KernelCpuCyclePerUidBpfEP7_JNIEnv"]
        pub(crate) unsafe fn register_com_android_internal_os_KernelCpuCyclePerUidBpf(
            env: *mut JNIEnv,
        ) -> c_int;

        #[link_name = "_ZN7android59register_com_android_internal_os_KernelCpuTotalBpfMapReaderEP7_JNIEnv"]
        pub(crate) unsafe fn register_com_android_internal_os_KernelCpuTotalBpfMapReader(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android57register_com_android_internal_os_KernelCpuUidBpfMapReaderEP7_JNIEnv"]
        pub(crate) unsafe fn register_com_android_internal_os_KernelCpuUidBpfMapReader(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android67register_com_android_internal_os_KernelSingleProcessCpuThreadReaderEP7_JNIEnv"]
        pub(crate) unsafe fn register_com_android_internal_os_KernelSingleProcessCpuThreadReader(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android58register_com_android_internal_os_KernelSingleUidTimeReaderEP7_JNIEnv"]
        pub(crate) unsafe fn register_com_android_internal_os_KernelSingleUidTimeReader(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android59register_com_android_internal_os_LongArrayMultiStateCounterEP7_JNIEnv"]
        pub(crate) unsafe fn register_com_android_internal_os_LongArrayMultiStateCounter(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android54register_com_android_internal_os_LongMultiStateCounterEP7_JNIEnv"]
        pub(crate) unsafe fn register_com_android_internal_os_LongMultiStateCounter(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android39register_com_android_internal_os_ZygoteEP7_JNIEnv"]
        pub(crate) unsafe fn register_com_android_internal_os_Zygote(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android52register_com_android_internal_os_ZygoteCommandBufferEP7_JNIEnv"]
        pub(crate) unsafe fn register_com_android_internal_os_ZygoteCommandBuffer(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android43register_com_android_internal_os_ZygoteInitEP7_JNIEnv"]
        pub(crate) unsafe fn register_com_android_internal_os_ZygoteInit(env: *mut JNIEnv)
        -> c_int;
        #[link_name = "_ZN7android50register_com_android_internal_security_VerityUtilsEP7_JNIEnv"]
        pub(crate) unsafe fn register_com_android_internal_security_VerityUtils(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android45register_com_android_internal_util_ArrayUtilsEP7_JNIEnv"]
        pub(crate) unsafe fn register_com_android_internal_util_ArrayUtils(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android52register_com_android_internal_util_VirtualRefBasePtrEP7_JNIEnv"]
        pub(crate) unsafe fn register_com_android_internal_util_VirtualRefBasePtr(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android43register_android_window_WindowInfosListenerEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_window_WindowInfosListener(env: *mut JNIEnv)
        -> c_int;
        #[link_name = "_ZN7android37register_android_window_ScreenCaptureEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_window_ScreenCapture(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android19register_jni_commonEP7_JNIEnv"]
        pub(crate) unsafe fn register_jni_common(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android43register_android_tracing_PerfettoDataSourceEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_tracing_PerfettoDataSource(env: *mut JNIEnv)
        -> c_int;
        #[link_name = "_ZN7android51register_android_tracing_PerfettoDataSourceInstanceEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_tracing_PerfettoDataSourceInstance(
            env: *mut JNIEnv,
        ) -> c_int;
        #[link_name = "_ZN7android41register_android_tracing_PerfettoProducerEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_tracing_PerfettoProducer(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android42register_android_window_InputTransferTokenEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_window_InputTransferToken(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android41register_android_view_WindowManagerGlobalEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_view_WindowManagerGlobal(env: *mut JNIEnv) -> c_int;
        #[link_name = "_ZN7android64register_android_view_contentcapture_ContentCaptureNativeHelpersEP7_JNIEnv"]
        pub(crate) unsafe fn register_android_view_contentcapture_ContentCaptureNativeHelpers(
            env: *mut JNIEnv,
        ) -> c_int;
    }
}
