use super::{IdmlError, Result};

/// An IDML package reader backed by the shared bounded package implementation.
pub(super) struct Package<'a> {
    inner: waraq_idml::Package<'a>,
}

impl<'a> Package<'a> {
    pub(super) fn open(bytes: &'a [u8]) -> Result<Self> {
        waraq_idml::Package::open(bytes).map(|inner| Package { inner }).map_err(|e| IdmlError::NotIdml(e.to_string()))
    }

    /// Reads the designmap, XML parts, included resources and metadata with the shared parser.
    pub(super) fn document(&mut self) -> Result<waraq_idml::model::ModelDocument> {
        self.inner.document().map(waraq_idml::model::ModelDocument::from_package).map_err(|e| match e {
            waraq_idml::Error::TooLarge { part, limit } => IdmlError::Part { part, msg: format!("larger than the {limit}-byte package read limit") },
            waraq_idml::Error::Part { part, msg } => IdmlError::Part { part, msg },
            other => IdmlError::NotIdml(other.to_string()),
        })
    }
}

#[cfg(test)]
pub(crate) use waraq_idml::value::percent_decode;
pub(crate) use waraq_idml::value::uri_to_path;
