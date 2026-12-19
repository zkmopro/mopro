// --- Circom Example of using groth16 proving and verifying circuits ---

// Module containing the Circom circuit logic (Multiplier2)
#[macro_use]
mod circom;
pub use circom::{
    generate_circom_proof, verify_circom_proof, CircomProof, CircomProofResult, ProofLib, G1, G2,
};

mod witness {
    rust_witness::witness!(multiplier2);
    rust_witness::witness!(multiplier2bls);
}

crate::set_circom_circuits! {
    ("multiplier2_final.zkey", circom_prover::witness::WitnessFn::RustWitness(witness::multiplier2_witness)),
    // Demo key from a single local setup; use a zkey from your own trusted setup in production.
    ("multiplier2_bls_final.zkey", circom_prover::witness::WitnessFn::RustWitness(witness::multiplier2bls_witness)),
}

#[cfg(test)]
mod circom_tests {
    use crate::circom::{generate_circom_proof, verify_circom_proof, ProofLib};
    use circom_prover::prover::circom::{CURVE_BLS12_381, CURVE_BN254};

    const ZKEY_PATH: &str = "./test-vectors/circom/multiplier2_final.zkey";
    const BLS_ZKEY_PATH: &str = "./test-vectors/circom/multiplier2_bls_final.zkey";

    // The BN254 zkey exposes [c, a] as public signals.
    #[test]
    fn test_multiplier2() {
        let circuit_inputs = "{\"a\":[\"2\"],\"b\":[\"3\"]}".to_string();
        let result =
            generate_circom_proof(ZKEY_PATH.to_string(), circuit_inputs, ProofLib::Arkworks);
        assert!(result.is_ok());
        let proof = result.unwrap();
        assert_eq!(proof.inputs, vec!["6", "2"]);
        assert_eq!(proof.proof.curve, CURVE_BN254);
        assert!(verify_circom_proof(ZKEY_PATH.to_string(), proof, ProofLib::Arkworks).unwrap());
    }

    #[test]
    fn test_multiplier2_bls() {
        let circuit_inputs = "{\"a\":[\"3\"],\"b\":[\"5\"]}".to_string();
        let result = generate_circom_proof(
            BLS_ZKEY_PATH.to_string(),
            circuit_inputs,
            ProofLib::Arkworks,
        );
        assert!(result.is_ok());
        let proof = result.unwrap();
        assert_eq!(proof.inputs, vec!["15", "3"]);
        assert_eq!(proof.proof.curve, CURVE_BLS12_381);
        assert!(verify_circom_proof(BLS_ZKEY_PATH.to_string(), proof, ProofLib::Arkworks).unwrap());
    }

    #[test]
    #[ignore = "needs circom-prover's `rapidsnark` feature, which the scaffold does not enable by default"]
    fn test_multiplier2_bls_rapidsnark() {
        let circuit_inputs = "{\"a\":[\"3\"],\"b\":[\"5\"]}".to_string();
        let proof = generate_circom_proof(
            BLS_ZKEY_PATH.to_string(),
            circuit_inputs,
            ProofLib::Rapidsnark,
        )
        .unwrap();
        assert_eq!(proof.inputs, vec!["15", "3"]);
        assert_eq!(proof.proof.curve, CURVE_BLS12_381);
        assert!(
            verify_circom_proof(BLS_ZKEY_PATH.to_string(), proof, ProofLib::Rapidsnark).unwrap()
        );
    }
}
