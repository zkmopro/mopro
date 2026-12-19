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

    const BN254_ZKEY: &str = "./test-vectors/circom/multiplier2_final.zkey";
    const BLS12_381_ZKEY: &str = "./test-vectors/circom/multiplier2_bls_final.zkey";

    fn prove_and_verify(zkey_path: &str, proof_lib: ProofLib) {
        let circuit_inputs = "{\"a\":[\"3\"],\"b\":[\"5\"]}".to_string();
        let mut result =
            generate_circom_proof(zkey_path.to_string(), circuit_inputs, proof_lib.clone())
                .unwrap();
        // The public signals are c, then a.
        assert_eq!(result.inputs, vec!["15", "3"]);
        assert!(
            verify_circom_proof(zkey_path.to_string(), result.clone(), proof_lib.clone()).unwrap()
        );

        result.proof.a.x = "not a number".to_string();
        assert!(verify_circom_proof(zkey_path.to_string(), result, proof_lib).is_err());
    }

    #[test]
    fn test_multiplier2() {
        prove_and_verify(BN254_ZKEY, ProofLib::Arkworks);
    }

    #[test]
    fn test_multiplier2_bls() {
        prove_and_verify(BLS12_381_ZKEY, ProofLib::Arkworks);
    }

    #[test]
    #[ignore = "needs circom-prover's `rapidsnark` feature, which the scaffold does not enable by default"]
    fn test_multiplier2_bls_rapidsnark() {
        prove_and_verify(BLS12_381_ZKEY, ProofLib::Rapidsnark);
    }
}
