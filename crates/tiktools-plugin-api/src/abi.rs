//! Intentionally small C ABI for trusted native plugins.
//!
//! The ABI only moves pointers, lengths, status codes, and serialized bytes.
//! It never moves `String`, `Vec`, `HashMap`, Rust trait objects, or futures
//! across a dynamic-library boundary.

use std::ffi::c_void;

use crate::{TIKTOOLS_PLUGIN_ABI_VERSION, TIKTOOLS_PLUGIN_PROTOCOL_VERSION};

/// Name of the exported function the host resolves in a native library,
/// NUL-terminated for `dlsym`/`GetProcAddress`. It must have the [`PluginInit`]
/// signature.
pub const TIKTOOLS_PLUGIN_INIT_SYMBOL: &[u8] = b"tiktools_plugin_init\0";

/// Result code returned by [`TikToolsPluginApi::handle_message`]. The
/// discriminants are part of the C ABI and never change.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluginStatus {
    /// The request was handled and a response buffer was written.
    Ok = 0,
    /// The request bytes were malformed or named an unknown operation.
    InvalidRequest = 1,
    /// The plugin failed while handling an otherwise valid request.
    InternalError = 2,
    /// The plugin cannot serve this host (version or capability mismatch).
    Incompatible = 3,
}

impl PluginStatus {
    /// True only for [`PluginStatus::Ok`].
    pub const fn is_ok(self) -> bool {
        matches!(self, Self::Ok)
    }
}

/// A buffer allocated and owned by a plugin until `free_buffer` is called.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct PluginBuffer {
    /// Start of the allocation, or null when empty.
    pub ptr: *mut u8,
    /// Number of initialized bytes at `ptr`.
    pub len: usize,
    /// Size of the allocation in bytes, so the owner can free it correctly.
    pub capacity: usize,
}

impl PluginBuffer {
    /// A buffer with a null pointer and zero length and capacity, the value
    /// the host passes in before a call and a plugin returns when it has
    /// nothing to hand back.
    pub const fn empty() -> Self {
        Self {
            ptr: std::ptr::null_mut(),
            len: 0,
            capacity: 0,
        }
    }
}

/// The only native functions the host calls after loading a plugin.
///
/// Plugins should export an `extern "C" fn tiktools_plugin_init() -> *const
/// TikToolsPluginApi` function returning a pointer to a static table.
#[repr(C)]
pub struct TikToolsPluginApi {
    /// Must equal [`crate::TIKTOOLS_PLUGIN_ABI_VERSION`].
    pub abi_version: u32,
    /// Must equal [`crate::TIKTOOLS_PLUGIN_PROTOCOL_VERSION`].
    pub protocol_version: u32,
    /// Optional constructor returning an opaque per-instance context that the
    /// host passes back to every other call.
    pub create: Option<unsafe extern "C" fn() -> *mut c_void>,
    /// Optional destructor for the context returned by `create`.
    pub destroy: Option<unsafe extern "C" fn(*mut c_void)>,
    /// Required entry point. The host passes the context, a pointer and length
    /// of a serialized [`crate::PluginRequest`], and an out-buffer the plugin
    /// fills with a serialized response; the host later releases that buffer
    /// through `free_buffer`.
    pub handle_message: Option<
        unsafe extern "C" fn(
            context: *mut c_void,
            request_ptr: *const u8,
            request_len: usize,
            response: *mut PluginBuffer,
        ) -> PluginStatus,
    >,
    /// Required deallocator for buffers the plugin filled, so memory is always
    /// freed by the allocator that produced it.
    pub free_buffer: Option<unsafe extern "C" fn(*mut PluginBuffer)>,
}

impl TikToolsPluginApi {
    /// True when both versions match the host and the required entry points
    /// (`handle_message`, `free_buffer`) are present.
    pub const fn is_compatible(&self) -> bool {
        self.abi_version == TIKTOOLS_PLUGIN_ABI_VERSION
            && self.protocol_version == TIKTOOLS_PLUGIN_PROTOCOL_VERSION
            && self.handle_message.is_some()
            && self.free_buffer.is_some()
    }
}

/// Exported symbol type. The library must retain ownership of the returned
/// API table for as long as the host keeps the plugin loaded.
pub type PluginInit = unsafe extern "C" fn() -> *const TikToolsPluginApi;
