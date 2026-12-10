//! Built-in self-test: key → address vectors pinned from outside this codebase,
//! plus an honest per-chain coverage table.
//!
//! A prefix or round-trip test cannot catch a wrong hash (that is how `sui` and `inj`
//! shipped wrong in 0.8.1). Only a key → address pair produced by someone else can.
//! [`coverage`] says, for every menu chain, how much of that proof exists today, and a
//! unit test fails if a chain is added without being classified.

use crate::chains::Chain;
use crate::verify::verify_address;

const ED_SEED: &str = "9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60";
const ONE: &str = "0000000000000000000000000000000000000000000000000000000000000001";

/// One pinned key → address pair.
#[derive(Clone, Copy, Debug)]
pub struct Vector {
    pub chain: &'static str,
    pub key: &'static str,
    pub address: &'static str,
    /// Where the expected address comes from (not this codebase).
    pub source: &'static str,
}

const SRC_ED: &str = "RFC 8032 test 1 seed; independent implementation";
const SRC_ONE: &str = "secp256k1 private key 1; published / independent implementation";

/// Full-pipeline vectors: secret → pubkey → hash → encoding.
pub const VECTORS: &[Vector] = &[
    Vector {
        chain: "sol",
        key: ED_SEED,
        address: "FVen3X669xLzsi6N2V91DoiyzHzg1uAgqiT8jZ9nS96Z",
        source: SRC_ED,
    },
    Vector {
        chain: "near",
        key: ED_SEED,
        address: "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a",
        source: SRC_ED,
    },
    Vector {
        chain: "hedera",
        key: ED_SEED,
        address: "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a",
        source: SRC_ED,
    },
    Vector {
        chain: "sui",
        key: ED_SEED,
        address: "0x304af458e90e97c841685b8cbbc59b909f3e2cf150df590ada4c81452c29737d",
        source: "Mysten Sui vectors; BLAKE2b-256",
    },
    Vector {
        chain: "aptos",
        key: ED_SEED,
        address: "0x63c5215e87770d17b9f4cd47c777e322f4eb152cfd2054c1080fd9d57c48913b",
        source: SRC_ED,
    },
    Vector {
        chain: "xlm",
        key: ED_SEED,
        address: "GDLVVGABQKYQVN6VJP7NHSLEA45A5YLS6PNKMIZFV4BBU2HXA5IRVHUR",
        source: SRC_ED,
    },
    Vector {
        chain: "icp",
        key: ED_SEED,
        address: "e73il-iz5tp-nkgt7-idxyw-ngkah-47bpv-qdase-pzde6-g6vwc-a3eql-jae",
        source: SRC_ED,
    },
    Vector {
        chain: "ada",
        key: ED_SEED,
        address: "addr1vy6aahffs2sreuu70h8q8jpen98lmmpwc6cy788j6s8xrgcpajqhn",
        source: SRC_ED,
    },
    Vector {
        chain: "btc",
        key: ONE,
        address: "1BgGZ9tcN4rm9KBzDn7KprQz87SZ26SAMH",
        source: SRC_ONE,
    },
    Vector {
        chain: "btc-segwit",
        key: ONE,
        address: "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4",
        source: "BIP-173 test vector",
    },
    Vector {
        chain: "evm",
        key: ONE,
        address: "0x7e5f4552091a69125d5dfcb7b8c2659029395bdf",
        source: SRC_ONE,
    },
    Vector {
        chain: "trx",
        key: ONE,
        address: "TMVQGm1qAQYVdetCeGRRkTWYYrLXuHK2HC",
        source: SRC_ONE,
    },
    Vector {
        chain: "ltc",
        key: ONE,
        address: "LVuDpNCSSj6pQ7t9Pv6d6sUkLKoqDEVUnJ",
        source: SRC_ONE,
    },
    Vector {
        chain: "doge",
        key: ONE,
        address: "DFpN6QqFfUm3gKNaxN6tNcab1FArL9cZLE",
        source: SRC_ONE,
    },
    Vector {
        chain: "xrp",
        key: ONE,
        address: "rBgGZ9tc4him9KBzD8fKFiQz3fSZpaSwMH",
        source: SRC_ONE,
    },
    Vector {
        chain: "inj",
        key: ONE,
        address: "inj10e0525sfrf53yh2aljmm3sn9jq5njk7lwfmzjf",
        source: SRC_ONE,
    },
];

/// How much outside-world proof exists for a chain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coverage {
    /// A key → address vector from outside this codebase runs in [`run`].
    Full,
    /// Only the last steps (hash → address encoding) have an outside vector; the
    /// key → hash step is not pinned.
    EncodingOnly,
    /// No outside vector yet. Treat generated addresses with extra care.
    Unverified,
}

impl Coverage {
    pub fn label(self) -> &'static str {
        match self {
            Coverage::Full => "full",
            Coverage::EncodingOnly => "encoding-only",
            Coverage::Unverified => "UNVERIFIED",
        }
    }
}

/// Chains whose full pipeline is covered by a vector that lives in the chain's own
/// tests (seed → address) rather than in [`VECTORS`].
const FULL_IN_CHAIN_TESTS: &[&str] = &["xtz", "ton", "algo"];

/// Chains with an outside vector for the hash → address encoding only.
const ENCODING_ONLY: &[&str] = &[
    "bch", "zec", "stx", "dcr", "ckb", "dot", "erd", "fil", "kaspa",
];

/// Everything else is [`Coverage::Unverified`]; keep this list explicit so adding a
/// chain forces a conscious classification (see the coverage test).
const UNVERIFIED: &[&str] = &[
    "btc-taproot",
    "dash",
    "btg",
    "rvn",
    "mona",
    "vtc",
    "dgb",
    "ppc",
    "qtum",
    "via",
    "xpm",
    "emc2",
    "sys",
    "nvc",
    "cdn",
    "cosmos",
    "osmo",
    "sei",
    "tia",
    "dydx",
    "ksm",
];

/// Coverage of a menu chain id, or `None` for an id that is not a menu wallet chain.
pub fn coverage(chain_id: &str) -> Option<Coverage> {
    let id = chain_id.trim().to_ascii_lowercase();
    if VECTORS.iter().any(|v| v.chain == id) || FULL_IN_CHAIN_TESTS.contains(&id.as_str()) {
        Some(Coverage::Full)
    } else if ENCODING_ONLY.contains(&id.as_str()) {
        Some(Coverage::EncodingOnly)
    } else if UNVERIFIED.contains(&id.as_str()) {
        Some(Coverage::Unverified)
    } else {
        None
    }
}

/// Outcome of running one [`Vector`].
#[derive(Clone, Debug)]
pub struct VectorResult {
    pub vector: Vector,
    pub error: Option<String>,
}

impl VectorResult {
    pub fn ok(&self) -> bool {
        self.error.is_none()
    }
}

/// Run every pinned vector through the same code path as `verify`.
pub fn run() -> Vec<VectorResult> {
    VECTORS
        .iter()
        .map(|v| VectorResult {
            vector: *v,
            error: verify_address(v.chain, v.address, v.key).err(),
        })
        .collect()
}

/// Wallet chain ids that are in the menu (excludes deploy modes).
pub fn wallet_chain_ids() -> Vec<&'static str> {
    Chain::all_ids()
        .into_iter()
        .filter(|id| !crate::DEPLOY_MODES.iter().any(|(m, _)| m == id))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_pinned_vectors_pass() {
        for r in run() {
            assert!(r.ok(), "{}: {:?}", r.vector.chain, r.error);
        }
    }

    /// Adding a chain without classifying it here fails CI — that is the point.
    #[test]
    fn every_menu_chain_is_classified_exactly_once() {
        let mut seen = std::collections::HashSet::new();
        for id in VECTORS.iter().map(|v| v.chain).chain(
            FULL_IN_CHAIN_TESTS
                .iter()
                .chain(ENCODING_ONLY)
                .chain(UNVERIFIED)
                .copied(),
        ) {
            // A chain may carry several vectors, but never sit in two lists.
            if VECTORS.iter().any(|v| v.chain == id) {
                continue;
            }
            assert!(
                seen.insert(id),
                "{id} is listed in more than one coverage list"
            );
        }
        for id in wallet_chain_ids() {
            assert!(coverage(id).is_some(), "chain {id} has no coverage entry");
        }
        for id in seen.iter().copied().chain(VECTORS.iter().map(|v| v.chain)) {
            assert!(
                wallet_chain_ids().contains(&id),
                "{id} is classified but is not a menu chain"
            );
        }
    }

    #[test]
    fn full_chains_in_chain_tests_are_not_duplicated_in_vectors() {
        for id in FULL_IN_CHAIN_TESTS {
            assert!(!VECTORS.iter().any(|v| v.chain == *id));
        }
    }
}
