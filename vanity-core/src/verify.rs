//! Verify that a private key (or CREATE2 salt) derives the claimed address.

use crate::chain::ChainGrinder;
use crate::chains::Chain;
use hex::FromHex;

/// Returns `Ok(())` when `key` derives `address` on `chain`.
///
/// Accepted key encodings (tried in order):
/// - hex (with or without `0x`) — 32-byte secret / salt
/// - base58 (Solana Phantom / Solflare 64-byte keypair, or raw 32-byte secret)
pub fn verify_address(chain_id: &str, address: &str, key: &str) -> Result<(), String> {
    let chain = Chain::from_id(chain_id)?;
    let secret = parse_secret(key)?;
    let attempt = crate::chain::GrindAttempt::Secret32(secret);
    let derived = chain.finalize(attempt);
    // CashAddr may be given with or without the `bitcoincash:` HRP.
    let strip = |a: &str| -> String {
        let a = a.trim();
        if chain_id.eq_ignore_ascii_case("bch") {
            let lower = a.to_ascii_lowercase();
            lower
                .strip_prefix("bitcoincash:")
                .unwrap_or(&lower)
                .to_string()
        } else {
            a.to_string()
        }
    };
    if strip(&derived.address).eq_ignore_ascii_case(&strip(address)) {
        Ok(())
    } else {
        Err(format!(
            "key does not derive address\n  claimed:  {address}\n  derived:  {}",
            derived.address
        ))
    }
}

fn parse_secret(key: &str) -> Result<[u8; 32], String> {
    let trimmed = key.trim();
    if let Some(bytes) = try_hex(trimmed) {
        return bytes;
    }
    // base58 — Solana keypair (64 bytes) or 32-byte secret
    let decoded = bs58::decode(trimmed)
        .into_vec()
        .map_err(|e| format!("invalid key encoding (not hex or base58): {e}"))?;
    match decoded.len() {
        32 => {
            let mut out = [0u8; 32];
            out.copy_from_slice(&decoded);
            Ok(out)
        }
        64 => {
            // Solana keypair JSON/base58: first 32 = secret
            let mut out = [0u8; 32];
            out.copy_from_slice(&decoded[..32]);
            Ok(out)
        }
        n => Err(format!(
            "decoded key is {n} bytes — expected 32 (secret) or 64 (Solana keypair)"
        )),
    }
}

fn try_hex(s: &str) -> Option<Result<[u8; 32], String>> {
    let stripped = s.strip_prefix("0x").unwrap_or(s);
    if !stripped.chars().all(|c| c.is_ascii_hexdigit()) || stripped.len() != 64 {
        return None;
    }
    Some(<[u8; 32]>::from_hex(stripped).map_err(|e| format!("invalid hex key: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chain::ChainGrinder;
    use crate::chains::Chain;

    #[test]
    fn verify_evm_roundtrip() {
        let chain = Chain::from_id("evm").unwrap();
        let (addr, attempt) = chain.grind_attempt();
        let kp = chain.finalize(attempt);
        let hex_key = &kp.exports[0].value;
        assert!(verify_address("evm", &addr, hex_key).is_ok());
        assert!(verify_address("evm", &addr, &format!("0x{hex_key}")).is_ok());
        assert!(verify_address("evm", "0xdeadface", hex_key).is_err());
    }

    #[test]
    fn verify_new_chains_roundtrip_and_reject_tampered() {
        for id in ["zec", "bch", "stx", "dcr", "ckb"] {
            let chain = Chain::from_id(id).unwrap();
            let (addr, attempt) = chain.grind_attempt();
            let kp = chain.finalize(attempt);
            let key = &kp.exports[0].value;
            assert!(verify_address(id, &addr, key).is_ok(), "{id} roundtrip");
            // Change the last character to a *different letter* (compare is
            // case-insensitive, so `Q` → `q` would still match).
            let mut bad = addr.clone();
            let last = bad.pop().unwrap();
            bad.push(if last.eq_ignore_ascii_case(&'q') {
                'p'
            } else {
                'q'
            });
            assert!(verify_address(id, &bad, key).is_err(), "{id} tampered");
        }
    }

    #[test]
    fn verify_bch_accepts_bare_and_prefixed() {
        let chain = Chain::from_id("bch").unwrap();
        let (addr, attempt) = chain.grind_attempt();
        let key = chain.finalize(attempt).exports[0].value.clone();
        let bare = addr.strip_prefix("bitcoincash:").unwrap();
        assert!(verify_address("bch", bare, &key).is_ok());
        assert!(verify_address("bch", &addr, &key).is_ok());
    }

    /// Full derivation (key → address) pinned against references produced outside
    /// this codebase: published vectors and an independent Python implementation.
    /// A prefix or round-trip test cannot catch a wrong hash; this can.
    #[test]
    fn derivation_matches_independent_references() {
        // RFC 8032 test 1 seed (ed25519 chains) and private key 1 (secp256k1 chains).
        let ed = "9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60";
        let one = "0000000000000000000000000000000000000000000000000000000000000001";
        let ed_cases = [
            ("sol", "FVen3X669xLzsi6N2V91DoiyzHzg1uAgqiT8jZ9nS96Z"),
            (
                "near",
                "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a",
            ),
            (
                "hedera",
                "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a",
            ),
            (
                "sui",
                "0x304af458e90e97c841685b8cbbc59b909f3e2cf150df590ada4c81452c29737d",
            ),
            (
                "aptos",
                "0x63c5215e87770d17b9f4cd47c777e322f4eb152cfd2054c1080fd9d57c48913b",
            ),
            (
                "xlm",
                "GDLVVGABQKYQVN6VJP7NHSLEA45A5YLS6PNKMIZFV4BBU2HXA5IRVHUR",
            ),
            (
                "icp",
                "e73il-iz5tp-nkgt7-idxyw-ngkah-47bpv-qdase-pzde6-g6vwc-a3eql-jae",
            ),
            (
                "ada",
                "addr1vy6aahffs2sreuu70h8q8jpen98lmmpwc6cy788j6s8xrgcpajqhn",
            ),
        ];
        for (id, want) in ed_cases {
            verify_address(id, want, ed).unwrap_or_else(|e| panic!("{id}: {e}"));
        }
        let secp_cases = [
            ("btc", "1BgGZ9tcN4rm9KBzDn7KprQz87SZ26SAMH"),
            ("btc-segwit", "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4"),
            ("evm", "0x7e5f4552091a69125d5dfcb7b8c2659029395bdf"),
            ("trx", "TMVQGm1qAQYVdetCeGRRkTWYYrLXuHK2HC"),
            ("ltc", "LVuDpNCSSj6pQ7t9Pv6d6sUkLKoqDEVUnJ"),
            ("doge", "DFpN6QqFfUm3gKNaxN6tNcab1FArL9cZLE"),
            ("xrp", "rBgGZ9tc4him9KBzD8fKFiQz3fSZpaSwMH"),
            ("inj", "inj10e0525sfrf53yh2aljmm3sn9jq5njk7lwfmzjf"),
        ];
        for (id, want) in secp_cases {
            verify_address(id, want, one).unwrap_or_else(|e| panic!("{id}: {e}"));
        }
    }
}
