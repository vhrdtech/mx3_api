//! Parts created by MPN and maker, with no stock and no box (LAB-12).
//!
//! A part a supplier does not carry, or one not in hand yet, gets a record the crawlers can price. The maker is
//! matched as [`crate::endpoints::companies::CompaniesMap::find_maker`] matches it; a part of that MPN and maker that
//! exists already is answered, not created again.

use serde::{Deserialize, Serialize};

#[cfg(feature = "client")]
use crate::blocking::BlockingClient;
use crate::endpoints::crawler::Supplier;
use crate::endpoints::part::PartId;

pub const EP_PART_ADD: &str = "/part/add";

/// The most MPNs one [`AddParts`] names.
pub const ADD_PARTS_MAX: usize = 1000;

/// Creates the parts of these MPNs by one maker (lab:write).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AddParts {
    /// Manufacturer part numbers
    pub mpns: Vec<String>,
    /// The maker: a company's name or synonym, exact or loose; a maker mx3 does not know is refused
    pub maker: String,
    /// Parameters of each new part, `(name, text)`: the text is parsed into the parameter's type, an unknown name
    /// creates a text parameter. Parts that exist already are left as they are.
    #[serde(default)]
    pub params: Vec<(String, String)>,
    /// Queue every named part for the crawler now; without it new parts wait their turn in the crawler's queues
    #[serde(default)]
    pub crawl: bool,
    /// With `crawl`: queue at this supplier only
    #[serde(default)]
    pub supplier: Option<Supplier>,
}

/// One MPN of [`AddParts`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartAdded {
    pub mpn: String,
    pub part: PartId,
    /// Created now; `false`: the part of this MPN and maker existed already
    pub created: bool,
    /// Maker-less parts of the same MPN: merge candidates (`/part/merge`)
    #[serde(default)]
    pub stubs: Vec<PartId>,
}

/// The answer to [`AddParts`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartsAdded {
    /// The company the maker matched, by its own name
    pub maker: String,
    /// One per MPN, in the asked order
    pub parts: Vec<PartAdded>,
    /// The parts were queued for the crawler
    pub crawl_queued: bool,
}

#[cfg(feature = "client")]
pub fn add_parts(c: &BlockingClient, q: &AddParts) -> anyhow::Result<PartsAdded> {
    c.post_json(q, EP_PART_ADD)
}
