//! cudarc's `cusolver::safe` names over `hipsolver::safe`.

include!("safe_gen.rs");

impl DnHandle {
    /// Returns the raw hipSOLVER handle (cudarc-named alias of [`Self::raw_handle`]).
    #[must_use]
    pub fn cu(&self) -> super::sys::cusolverDnHandle_t {
        self.raw_handle()
    }
}

impl core::fmt::Debug for DnHandle {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("DnHandle")
            .field("handle", &self.raw_handle())
            .finish()
    }
}
