// Settings of a context and access to the C context.
use crate::util::*;
use crate::{sys, Context, Result};

/// # Settings, files, raw C access
impl Context {
    /// Closes the files of the context and frees its caches
    /// (`swe_ctx_close`); the context stays usable. As the manual (20.1)
    /// asks, the default ephemeris path is set again afterwards; call
    /// [`Context::set_ephe_path`] again for another directory.
    pub fn close(&mut self) {
        unsafe {
            sys::swe_ctx_close(self.as_ptr());
            sys::swe_ctx_set_ephe_path(self.as_ptr(), std::ptr::null());
        }
    }

    /// Name of the JPL ephemeris file for SEFLG_JPLEPH (`swe_ctx_set_jpl_file`).
    pub fn set_jpl_file(&mut self, fname: &str) -> Result<()> {
        let f = c_string(fname, "file name")?;
        unsafe { sys::swe_ctx_set_jpl_file(self.as_ptr(), f.as_ptr()) };
        Ok(())
    }

    /// The raw C context, for calling functions of [`sys`] not wrapped here.
    /// The pointer stays owned by this `Context`; do not free it.
    pub fn as_ptr(&mut self) -> *mut sys::swe_ctx {
        self.ptr.as_ptr()
    }
}
