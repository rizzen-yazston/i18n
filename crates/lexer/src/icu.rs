// This file is part of `i18n_lexer-rizzen-yazston` crate.

// For the terms of use, please see the file called `LICENSE-BSD-3-Clause` at
// the top level of the `i18n_lexer-rizzen-yazston` crate.

#![allow(unexpected_cfgs)]

#[cfg(all(
    not(feature = "icu_compiled_data"),
    not(feature = "icu_fs"),
    not(feature = "icu_blob")
))]
compile_error!(
    "At least 1 feature (\"icu_compiled_data\", \"icu_fs\" or \"ivu_blob\" must be enabled for this crate."
);

#[allow(unused_imports)]
use crate::IcuError;

use i18n_core::IcuDataProvider;
#[allow(unused_imports)]
use icu_properties::{CodePointSetData, CodePointSetDataBorrowed};

#[cfg(feature = "icu_compiled_data")]
use icu_properties::props::{PatternSyntax, PatternWhiteSpace};

#[cfg(feature = "icu_buffer")]
#[allow(unused_imports)]
use icu_provider::buf::{AsDeserializingBufferProvider, BufferProvider};

use icu_segmenter::{GraphemeClusterSegmenter, GraphemeClusterSegmenterBorrowed};

#[cfg(feature = "log")]
use log::{debug, error};

#[cfg(doc)]
use std::sync::{Arc, Mutex};

#[cfg(doc)]
use std::rc::Rc;

#[cfg(doc)]
use std::cell::RefCell;

/// A struct containing the payloads of the grapheme cluster segmenter,
/// Patten_Syntax property and Pattern_White_Space property.
pub struct IcuData {
    grapheme: GraphemeData,
    syntax: PropertyData,
    white_space: PropertyData,
}

impl IcuData {
    /// Creates an [`IcuData`] instance using provided [`IcuDataProvider`].
    pub fn try_new(data_provider: &IcuDataProvider) -> Result<IcuData, IcuError> {
        match data_provider {
            #[cfg(feature = "icu_compiled_data")]
            IcuDataProvider::Internal => {
                #[cfg(feature = "log")]
                debug!("Creating IcuData using internal ICU4X data.");

                Ok(IcuData {
                    grapheme: GraphemeData::Internal,
                    syntax: PropertyData::Internal,
                    white_space: PropertyData::Internal,
                })
            }

            #[cfg(feature = "icu_buffer")]
            IcuDataProvider::Buffer(provider) => {
                #[cfg(feature = "log")]
                debug!("Creating IcuData using file or memory blob custom data.");

                let grapheme = GraphemeClusterSegmenter::try_new_with_buffer_provider(provider)?;

                // Using try_new_unstable::<__marker__>() instead of
                // try_new_with_buffer_provider() as only 2 properties of the data is required.
                let syntax = CodePointSetData::try_new_unstable::<PatternSyntax>(
                    &provider.as_deserializing(),
                )?;
                let white_space = CodePointSetData::try_new_unstable::<PatternWhiteSpace>(
                    &provider.as_deserializing(),
                )?;

                Ok(IcuData {
                    grapheme: GraphemeData::Buffer(grapheme),
                    syntax: PropertyData::Buffer(syntax),
                    white_space: PropertyData::Buffer(white_space),
                })
            }

            #[cfg(all(
                feature = "icu_data_fallback",
                feature = "icu_buffer",
                feature = "icu_compiled_data"
            ))]
            IcuDataProvider::BufferInternal(provider) => {
                #[cfg(feature = "log")]
                debug!("Creating IcuData using file or memory blob custom data.");

                let grapheme =
                    match GraphemeClusterSegmenter::try_new_with_buffer_provider(provider) {
                        Ok(value) => GraphemeData::BufferInternal(value),
                        Err(_) => GraphemeData::Internal,
                    };

                // Using try_new_unstable::<__marker__>() instead of
                // try_new_with_buffer_provider() as only 2 properties of the data is required.
                let syntax = match CodePointSetData::try_new_unstable::<PatternSyntax>(
                    &provider.as_deserializing(),
                ) {
                    Ok(value) => PropertyData::BufferInternal(value),
                    Err(_) => PropertyData::Internal,
                };
                let white_space = match CodePointSetData::try_new_unstable::<PatternWhiteSpace>(
                    &provider.as_deserializing(),
                ) {
                    Ok(value) => PropertyData::BufferInternal(value),
                    Err(_) => PropertyData::Internal,
                };

                Ok(IcuData {
                    grapheme,
                    syntax,
                    white_space,
                })
            }
        }
    }

    /// Borrow the grapheme segmenter.
    ///
    /// See `i18n_lexer` crate on usage.
    pub fn grapheme_segmenter(&self) -> GraphemeClusterSegmenterBorrowed<'_> {
        match &self.grapheme {
            #[cfg(feature = "icu_compiled_data")]
            GraphemeData::Internal => GraphemeClusterSegmenter::new(),

            #[cfg(feature = "icu_buffer")]
            GraphemeData::Buffer(data) => data.as_borrowed(),

            #[cfg(all(
                feature = "icu_data_fallback",
                feature = "icu_buffer",
                feature = "icu_compiled_data"
            ))]
            GraphemeData::BufferInternal(data) => data.as_borrowed(),
        }
    }

    /// Obtain the source type for the grapheme segmenter.
    pub fn grapheme_segmenter_source(&self) -> &str {
        self.grapheme.source()
    }

    /// Borrow the Pattern_Syntax properties.
    ///
    /// See `i18n_lexer` crate on usage.
    pub fn syntax(&self) -> CodePointSetDataBorrowed<'_> {
        match &self.syntax {
            #[cfg(feature = "icu_compiled_data")]
            PropertyData::Internal => CodePointSetData::new::<PatternSyntax>(),

            #[cfg(feature = "icu_buffer")]
            PropertyData::Buffer(data) => data.as_borrowed(),

            #[cfg(all(
                feature = "icu_data_fallback",
                feature = "icu_buffer",
                feature = "icu_compiled_data"
            ))]
            PropertyData::BufferInternal(data) => data.as_borrowed(),
        }
    }

    /// Obtain the source type for the Pattern_Syntax properties.
    pub fn syntax_source(&self) -> &str {
        self.syntax.source()
    }

    /// Borrow the Pattern_White_Space properties.
    ///
    /// See `i18n_lexer` crate on usage.
    pub fn white_space(&self) -> CodePointSetDataBorrowed<'_> {
        match &self.white_space {
            #[cfg(feature = "icu_compiled_data")]
            PropertyData::Internal => CodePointSetData::new::<PatternWhiteSpace>(),

            #[cfg(feature = "icu_buffer")]
            PropertyData::Buffer(data) => data.as_borrowed(),

            #[cfg(all(
                feature = "icu_data_fallback",
                feature = "icu_buffer",
                feature = "icu_compiled_data"
            ))]
            PropertyData::BufferInternal(data) => data.as_borrowed(),
        }
    }

    /// Obtain the source type for the Pattern_White_Space properties.
    pub fn white_space_source(&self) -> &str {
        self.white_space.source()
    }
}

//
// ----- Internal structs, enums and functions
//

// Contains the grapheme segmenter data payloads.
#[allow(unused)]
#[derive(Debug)]
enum GraphemeData {
    #[cfg(feature = "icu_compiled_data")]
    Internal,

    #[cfg(feature = "icu_buffer")]
    Buffer(GraphemeClusterSegmenter),

    #[cfg(all(
        feature = "icu_data_fallback",
        feature = "icu_buffer",
        feature = "icu_compiled_data"
    ))]
    BufferInternal(GraphemeClusterSegmenter),
}

impl GraphemeData {
    fn source(&self) -> &str {
        match self {
            #[cfg(feature = "icu_compiled_data")]
            GraphemeData::Internal => "Internal",

            #[cfg(feature = "icu_buffer")]
            GraphemeData::Buffer(_) => "Buffer",

            #[cfg(all(
                feature = "icu_data_fallback",
                feature = "icu_buffer",
                feature = "icu_compiled_data"
            ))]
            GraphemeData::BufferInternal(_) => "BufferInternal",
        }
    }
}

#[allow(unused)]
#[derive(Debug)]
enum PropertyData {
    #[cfg(feature = "icu_compiled_data")]
    Internal,

    #[cfg(feature = "icu_buffer")]
    Buffer(CodePointSetData),

    #[cfg(all(
        feature = "icu_data_fallback",
        feature = "icu_buffer",
        feature = "icu_compiled_data"
    ))]
    BufferInternal(CodePointSetData),
}

impl PropertyData {
    fn source(&self) -> &str {
        match self {
            #[cfg(feature = "icu_compiled_data")]
            PropertyData::Internal => "Internal",

            #[cfg(feature = "icu_buffer")]
            PropertyData::Buffer(_) => "Buffer",

            #[cfg(all(
                feature = "icu_data_fallback",
                feature = "icu_buffer",
                feature = "icu_compiled_data"
            ))]
            PropertyData::BufferInternal(_) => "BufferInternal",
        }
    }
}
