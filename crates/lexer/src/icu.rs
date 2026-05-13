// This file is part of `i18n_lexer-rizzen-yazston` crate.

// For the terms of use, please see the file called `LICENSE-BSD-3-Clause` at
// the top level of the `i18n_lexer-rizzen-yazston` crate.

#![allow(unexpected_cfgs)]

#[allow(unused_imports)]
use crate::IcuError;

#[allow(unused_imports)]
use icu_properties::{CodePointSetData, CodePointSetDataBorrowed};

#[cfg(feature = "icu_compiled_data")]
use icu_properties::props::{PatternSyntax, PatternWhiteSpace};

#[cfg(feature = "buffer")]
#[allow(unused_imports)]
use icu_provider::buf::AsDeserializingBufferProvider;

#[cfg(feature = "blob")]
use icu_provider_blob::BlobDataProvider;

#[cfg(feature = "fs")]
use icu_provider_fs::FsDataProvider;

use icu_segmenter::{GraphemeClusterSegmenter, GraphemeClusterSegmenterBorrowed};

#[cfg(feature = "log")]
use log::{debug, error};

#[cfg(doc)]
use icu_provider_blob::BlobDataProvider;

#[cfg(doc)]
use icu_provider_fs::FsDataProvider;

#[cfg(doc)]
use std::sync::{Arc, Mutex};

#[cfg(doc)]
use std::rc::Rc;

#[cfg(doc)]
use std::cell::RefCell;

/// Indicates which data provider to use for various supported ICU4X components:
///
/// * Internal (Preferred): Will use the internal `BakedDateProvider` of
///   various ICU4X components. Requires the `icu_compiled_data` feature. The
///   internal data of ICU4X components is sufficient for most localisation use
///   cases, and ICU4X recommends using it.
///
/// * Blob: For various ICU4X components, will use the [`BlobDataProvider`].
///   Requires the `blob` feature, an alternative provider when the internal
///   data of ICU4X components is insufficient for a particular use case.
///
/// * Fs: For the various ICU4X components, will use the [`FsDataProvider`].
///   Requires the `fs` feature, an alternative provider when the internal data
///   of ICU4X components is insufficient for a particular use case.
#[derive(Debug)]
pub enum IcuDataProvider {
    #[cfg(feature = "icu_compiled_data")]
    Internal,

    #[cfg(feature = "blob")]
    Blob(BlobDataProvider, IcuData),

    #[cfg(feature = "fs")]
    Fs(FsDataProvider, IcuData),
}

impl IcuDataProvider {
    /// Create an `Blob` variant with the specified [`BlobDataProvider`].
    ///
    /// Requires the `blob` feature to have the `Blob` variant.
    #[cfg(feature = "blob")]
    pub fn try_new_with_buffer_provider(
        data_provider: BlobDataProvider,
    ) -> Result<IcuDataProvider, IcuError> {
        #[cfg(feature = "log")]
        debug!("Creating IcuDataProvider using buffer provider.");

        let grapheme_segmenter =
            GraphemeClusterSegmenter::try_new_with_buffer_provider(&data_provider)?;
        let syntax =
            CodePointSetData::try_new_unstable::<PatternSyntax>(&data_provider.as_deserializing())?;
        let white_space = CodePointSetData::try_new_unstable::<PatternWhiteSpace>(
            &data_provider.as_deserializing(),
        )?;
        Ok(IcuDataProvider::Blob(
            data_provider,
            IcuData {
                grapheme_segmenter,
                syntax,
                white_space,
            },
        ))
    }

    /// Create an `Fs` variant with the specified [`FsDataProvider`].
    ///
    /// Requires the `fs` feature to have the `Fs` variant.
    #[cfg(feature = "fs")]
    pub fn try_new_with_fs_provider(
        data_provider: FsDataProvider,
    ) -> Result<IcuDataProvider, IcuError> {
        #[cfg(feature = "log")]
        debug!("Creating IcuDataProvider using filesystem provider.");

        let grapheme_segmenter =
            GraphemeClusterSegmenter::try_new_with_buffer_provider(&data_provider)?;
        let syntax =
            CodePointSetData::try_new_unstable::<PatternSyntax>(&data_provider.as_deserializing())?;
        let white_space = CodePointSetData::try_new_unstable::<PatternWhiteSpace>(
            &data_provider.as_deserializing(),
        )?;
        Ok(IcuDataProvider::Fs(
            data_provider,
            IcuData {
                grapheme_segmenter,
                syntax,
                white_space,
            },
        ))
    }

    /// Get the Grapheme Cluster Segmenter from preloaded character data set.
    ///
    /// See `i18n_lexer` crate on usage.
    pub fn grapheme_segmenter(&self) -> GraphemeClusterSegmenterBorrowed<'_> {
        match self {
            #[cfg(feature = "icu_compiled_data")]
            IcuDataProvider::Internal => GraphemeClusterSegmenter::new(),

            #[cfg(feature = "blob")]
            IcuDataProvider::Blob(_, data) => data.grapheme_segmenter.as_borrowed(),

            #[cfg(feature = "fs")]
            IcuDataProvider::Fs(_, data) => data.grapheme_segmenter.as_borrowed(),
        }
    }

    /// Get the Pattern_Syntax data from preloaded character data set.
    ///
    /// See `i18n_lexer` crate on usage.
    pub fn syntax(&self) -> CodePointSetDataBorrowed<'_> {
        match self {
            #[cfg(feature = "icu_compiled_data")]
            IcuDataProvider::Internal => CodePointSetData::new::<PatternSyntax>(),

            #[cfg(feature = "blob")]
            IcuDataProvider::Blob(_, data) => data.syntax.as_borrowed(),

            #[cfg(feature = "fs")]
            IcuDataProvider::Fs(_, data) => data.syntax.as_borrowed(),
        }
    }

    /// Get the Pattern_White_Space data from preloaded character data set.
    ///
    /// See `i18n_lexer` crate on usage.
    pub fn white_space(&self) -> CodePointSetDataBorrowed<'_> {
        match self {
            #[cfg(feature = "icu_compiled_data")]
            IcuDataProvider::Internal => CodePointSetData::new::<PatternWhiteSpace>(),

            #[cfg(feature = "blob")]
            IcuDataProvider::Blob(_, data) => data.white_space.as_borrowed(),

            #[cfg(feature = "fs")]
            IcuDataProvider::Fs(_, data) => data.white_space.as_borrowed(),
        }
    }
}

#[allow(unused)]
#[derive(Debug)]
pub struct IcuData {
    grapheme_segmenter: GraphemeClusterSegmenter,
    syntax: CodePointSetData,
    white_space: CodePointSetData,
}
