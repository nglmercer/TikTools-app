//! Trusted native dynamic-library runtime.
#![deny(clippy::undocumented_unsafe_blocks)]

use std::path::Path;

use tiktools_plugin_api::{PluginManifest, PluginRuntimeKind};

use crate::{PluginInstance, PluginLoaderError, PluginRuntime};

#[cfg(all(feature = "native-plugins", not(target_os = "android")))]
use libloading::Library;
#[cfg(all(feature = "native-plugins", not(target_os = "android")))]
use std::ffi::c_void;
#[cfg(all(feature = "native-plugins", not(target_os = "android")))]
use tiktools_plugin_api::{
    abi::{PluginInit, PluginStatus, TIKTOOLS_PLUGIN_INIT_SYMBOL},
    TikToolsPluginApi,
};

#[derive(Default)]
pub struct NativePluginRuntime;

impl PluginRuntime for NativePluginRuntime {
    fn kind(&self) -> PluginRuntimeKind {
        PluginRuntimeKind::Native
    }

    #[cfg(any(not(feature = "native-plugins"), target_os = "android"))]
    fn load(
        &self,
        _manifest: &PluginManifest,
        _directory: &Path,
    ) -> Result<Box<dyn PluginInstance>, PluginLoaderError> {
        Err(PluginLoaderError::RuntimeUnavailable(
            "native plugins unavailable: this build/platform has no validated native ABI backend"
                .to_owned(),
        ))
    }

    #[cfg(all(feature = "native-plugins", not(target_os = "android")))]
    fn load(
        &self,
        manifest: &PluginManifest,
        directory: &Path,
    ) -> Result<Box<dyn PluginInstance>, PluginLoaderError> {
        if manifest.runtime != PluginRuntimeKind::Native {
            return Err(PluginLoaderError::Runtime(
                "runtime kind mismatch".to_owned(),
            ));
        }
        let entry = manifest.entry.as_str();
        let path = directory.join(entry);
        // SAFETY: loading a native plugin runs its initialisers. Native plugins
        // are trusted by definition (see the module docs); the path comes from
        // the validated manifest entry inside the plugin directory.
        let library = unsafe { Library::new(&path) }
            .map_err(|error| PluginLoaderError::Runtime(format!("{}: {error}", path.display())))?;
        // SAFETY: the symbol is looked up by the ABI-defined name and copied out
        // as the ABI-defined `PluginInit` signature; `library` is kept alive in
        // the returned instance for as long as the pointer can be called.
        let init: PluginInit = unsafe {
            *library.get(TIKTOOLS_PLUGIN_INIT_SYMBOL).map_err(|error| {
                PluginLoaderError::Runtime(format!("missing plugin init symbol: {error}"))
            })?
        };
        // SAFETY: `init` is the plugin's ABI entry point and takes no arguments.
        let api = unsafe { init() };
        if api.is_null() {
            return Err(PluginLoaderError::Runtime(
                "plugin returned a null API table".to_owned(),
            ));
        }
        // SAFETY: checked non-null above; the table is owned by the plugin and
        // valid while `library` stays loaded.
        let api_ref = unsafe { &*api };
        if !api_ref.is_compatible() {
            return Err(PluginLoaderError::Runtime(format!(
                "plugin ABI/protocol mismatch (abi={}, protocol={})",
                api_ref.abi_version, api_ref.protocol_version
            )));
        }
        let context = api_ref
            .create
            // SAFETY: `create` is the plugin's ABI constructor and takes no arguments.
            .map(|create| unsafe { create() })
            .unwrap_or(std::ptr::null_mut());
        Ok(Box::new(NativePluginInstance {
            id: manifest.id.clone(),
            _library: library,
            api,
            context,
            shut_down: false,
        }))
    }
}

#[cfg(all(feature = "native-plugins", not(target_os = "android")))]
struct NativePluginInstance {
    id: String,
    // The library must outlive the API table and any plugin context.
    _library: Library,
    api: *const TikToolsPluginApi,
    context: *mut c_void,
    // Set once `destroy` has run so a late call or the drop glue cannot reach
    // the plugin with a dangling or nulled context.
    shut_down: bool,
}

#[cfg(all(feature = "native-plugins", not(target_os = "android")))]
// SAFETY: native plugin code is trusted by definition. The host serializes
// calls (every entry point takes `&mut self`) and keeps the library alive for
// the whole instance lifetime, so the raw pointers are never used concurrently.
unsafe impl Send for NativePluginInstance {}

#[cfg(all(feature = "native-plugins", not(target_os = "android")))]
impl PluginInstance for NativePluginInstance {
    fn id(&self) -> &str {
        &self.id
    }

    fn handle_message(&mut self, request: &[u8]) -> Result<Vec<u8>, PluginLoaderError> {
        if self.shut_down {
            return Err(PluginLoaderError::Runtime(
                "plugin instance is shut down".to_owned(),
            ));
        }
        // SAFETY: `api` was checked non-null at load and the library outlives it.
        let api = unsafe { &*self.api };
        let handle_message = api.handle_message.ok_or_else(|| {
            PluginLoaderError::Runtime("plugin has no message handler".to_owned())
        })?;
        let free_buffer = api.free_buffer.ok_or_else(|| {
            PluginLoaderError::Runtime("plugin has no buffer destructor".to_owned())
        })?;
        let mut response = tiktools_plugin_api::PluginBuffer::empty();
        // SAFETY: `context` came from this plugin's `create` and has not been
        // destroyed (`shut_down` is false); the request slice and `response`
        // outlive the call.
        let status =
            unsafe { handle_message(self.context, request.as_ptr(), request.len(), &mut response) };
        let bytes = if status == PluginStatus::Ok {
            match copy_plugin_response(&response) {
                Ok(bytes) => bytes,
                Err(error) => {
                    // SAFETY: `response` was filled by this plugin's `handle_message`.
                    unsafe { free_buffer(&mut response) };
                    return Err(error);
                }
            }
        } else {
            Vec::new()
        };
        // SAFETY: `response` was filled by this plugin's `handle_message`.
        unsafe { free_buffer(&mut response) };
        if status != PluginStatus::Ok {
            return Err(PluginLoaderError::Runtime(format!(
                "plugin call failed: {status:?}"
            )));
        }
        Ok(bytes)
    }

    fn shutdown(&mut self) -> Result<(), PluginLoaderError> {
        self.destroy_context();
        Ok(())
    }
}

#[cfg(all(feature = "native-plugins", not(target_os = "android")))]
impl NativePluginInstance {
    /// Calls the plugin's `destroy` exactly once; later calls are no-ops.
    fn destroy_context(&mut self) {
        if self.shut_down {
            return;
        }
        self.shut_down = true;
        // SAFETY: `api` was checked non-null at load and the library outlives it.
        let api = unsafe { &*self.api };
        if let Some(destroy) = api.destroy {
            // SAFETY: `context` came from this plugin's `create` and this is
            // the only place it is destroyed (guarded by `shut_down`).
            unsafe { destroy(self.context) };
        }
        self.context = std::ptr::null_mut();
    }
}

#[cfg(all(feature = "native-plugins", not(target_os = "android")))]
impl Drop for NativePluginInstance {
    fn drop(&mut self) {
        // A dropped instance that was never shut down must still release the
        // plugin's state before `_library` unloads.
        self.destroy_context();
    }
}

#[cfg(all(feature = "native-plugins", not(target_os = "android")))]
fn copy_plugin_response(
    response: &tiktools_plugin_api::PluginBuffer,
) -> Result<Vec<u8>, PluginLoaderError> {
    if response.len > tiktools_plugin_api::MAX_FRAME_BYTES
        || (response.len > 0 && response.ptr.is_null())
    {
        return Err(PluginLoaderError::Runtime(
            "plugin returned an invalid buffer".to_owned(),
        ));
    }
    if response.len == 0 {
        return Ok(Vec::new());
    }

    // SAFETY: the validation above guarantees a non-null pointer and bounds
    // the number of bytes copied. The plugin owns the allocation until the
    // caller invokes its free_buffer function.
    Ok(unsafe { std::slice::from_raw_parts(response.ptr, response.len).to_vec() })
}

#[cfg(all(test, feature = "native-plugins", not(target_os = "android")))]
mod tests {
    use super::*;

    #[test]
    fn copies_empty_response_without_dereferencing_a_null_pointer() {
        let response = tiktools_plugin_api::PluginBuffer::empty();
        assert_eq!(copy_plugin_response(&response).unwrap(), Vec::<u8>::new());
    }

    #[test]
    fn rejects_non_empty_response_with_a_null_pointer() {
        let response = tiktools_plugin_api::PluginBuffer {
            ptr: std::ptr::null_mut(),
            len: 1,
            capacity: 0,
        };
        assert!(copy_plugin_response(&response).is_err());
    }

    #[test]
    fn rejects_responses_larger_than_the_frame_limit() {
        let response = tiktools_plugin_api::PluginBuffer {
            ptr: std::ptr::null_mut(),
            len: tiktools_plugin_api::MAX_FRAME_BYTES + 1,
            capacity: 0,
        };
        assert!(copy_plugin_response(&response).is_err());
    }
}
