use super::util::Keypair;
use crate::chain::{ChainGrinder, GrindAttempt, KeyExport, KeypairResult};
use crate::pattern::Pattern;

use super::util::{
    blake2b_var, build_hex_pattern, expected_from_pattern, grind_ed25519, hex_combinations,
    keypair_from_secret, matches_pattern, secret_from_attempt,
};

#[derive(Clone, Default)]
pub struct SuiGrinder;

impl SuiGrinder {
    fn derive_address(keypair: &Keypair) -> String {
        Self::address_from_pubkey(&keypair.pubkey().to_bytes())
    }

    fn address_from_pubkey(pubkey: &[u8; 32]) -> String {
        // Sui: BLAKE2b-256(flag || pubkey). Not a truncated BLAKE2b-512 — the output
        // length is part of the BLAKE2b parameters, so the two hashes differ.
        let mut input = Vec::with_capacity(33);
        input.push(0u8); // Ed25519 signature scheme flag
        input.extend_from_slice(pubkey);
        format!("0x{}", hex::encode(blake2b_var(&input, 32)))
    }
}

impl ChainGrinder for SuiGrinder {
    fn id(&self) -> &'static str {
        "sui"
    }

    fn display_name(&self) -> &'static str {
        "Sui"
    }

    fn grind_attempt(&self) -> (String, GrindAttempt) {
        grind_ed25519(Self::derive_address)
    }

    fn finalize(&self, attempt: GrindAttempt) -> KeypairResult {
        let secret_bytes = secret_from_attempt(attempt);
        let keypair = keypair_from_secret(secret_bytes);
        let address = Self::derive_address(&keypair);

        KeypairResult {
            address,
            exports: vec![KeyExport {
                label: "Private Key (hex)".into(),
                value: hex::encode(secret_bytes),
                hint: Some("Sui Wallet / Suiet import".into()),
            }],
        }
    }

    fn build_pattern(
        &self,
        prefix: Option<&str>,
        suffix: Option<&str>,
        contains: Option<&str>,
        _exact: bool,
    ) -> Result<Pattern, String> {
        build_hex_pattern(prefix, suffix, contains, true, 64)
    }

    fn expected_attempts(&self, pattern: &Pattern) -> f64 {
        expected_from_pattern(pattern, hex_combinations)
    }

    fn matches(&self, address: &str, pattern: &Pattern) -> bool {
        matches_pattern(address, pattern, true)
    }

    fn supports_exact_case(&self) -> bool {
        false
    }

    fn pattern_hint(&self) -> &'static str {
        "Hex characters (0-9, a-f). Optional 0x prefix."
    }
}

#[cfg(test)]
mod tests {
    use super::SuiGrinder;

    /// Public key → address pairs from Mysten's ts-sdks
    /// `packages/sui/test/unit/cryptography/ed25519-publickey.test.ts`
    /// (generated with the Sui CLI).
    #[test]
    fn matches_mysten_sdk_vectors() {
        for (pubkey, address) in [
            (
                "51d1915a8a32e3cbc64ecd070689088ace4d2be0d48e259cf4435495c7c20811",
                "0xd77a6cd55073e98d4029b1b0b8bd8d88f45f343dad2732fc9a7965094e635c55",
            ),
            (
                "d0f4c07d098d89a6e06da93d53fb2d599cca7399ec46aa2475adaa9d5d834df8",
                "0x7e8fd489c3d3cd9cc7cbcc577dc5d6de831e654edd9997d95c412d013e6eea23",
            ),
            (
                "e8bfe5d2e846b7fffd71fea72d0d3edb852fdaa6a75ff47ab67ee5594257d579",
                "0x3a1b4410ebe9c3386a429c349ba7929aafab739c277f97f32622b971972a14a2",
            ),
        ] {
            let pubkey: [u8; 32] = hex::decode(pubkey).unwrap().try_into().unwrap();
            assert_eq!(SuiGrinder::address_from_pubkey(&pubkey), address);
        }
    }
}
