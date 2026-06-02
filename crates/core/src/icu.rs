// This file is part of `i18n_core-rizzen-yazston` crate.
//
// For the terms of use, please see the file called `LICENSE-BSD-3-Clause` at
// the top level of the `i18n_core-rizzen-yazston` crate.

#![allow(unexpected_cfgs)]

#[cfg(all(not(feature = "icu_compiled_data"), not(feature = "icu_buffer"),))]
compile_error!(
    "At least 1 feature (\"icu_compiled_data\", \"icu_buffer\") must be enabled \
    for this crate."
);

#[cfg(doc)]
use icu_provider::DataProvider;

#[cfg(feature = "icu_buffer")]
use icu_provider::buf::BufferProvider;

/// The ICU4X's [`DataProvider`] to use in the various components of the
/// internationalisation library.
pub enum IcuDataProvider {
    #[cfg(feature = "icu_compiled_data")]
    /// Use the internal ICU4X compiled data.
    ///
    /// __Enabled with the `icu_compiled_data` Cargo feature.__
    Internal,

    #[cfg(feature = "icu_buffer")]
    /// Use custom data stored in a buffer, such as a file or memory blob.
    ///
    /// __Enabled with the `icu_buffer` Cargo feature.__
    Buffer(Box<dyn BufferProvider>),

    #[cfg(all(
        feature = "icu_data_fallback",
        feature = "icu_buffer",
        feature = "icu_compiled_data"
    ))]
    /// Use custom data stored in files; if the required data is missing, fallback
    /// to the internal compiled data.
    ///
    /// __Enabled with the `icu_data_fallback`, `icu_buffer` and
    /// `icu_compiled_data` Cargo features.__
    BufferInternal(Box<dyn BufferProvider>),
}
