//! cudarc's `cusolver::safe` names over `hipsolver::safe`.

include!("safe_gen.rs");

#[cfg_attr(docsrs, doc(cfg(feature = "import-as-cuda")))]
impl DnHandle {
    /// Returns the raw hipSOLVER handle (cudarc-named alias of [`Self::raw_handle`]).
    #[must_use]
    pub fn cu(&self) -> super::sys::cusolverDnHandle_t {
        self.raw_handle()
    }
}
