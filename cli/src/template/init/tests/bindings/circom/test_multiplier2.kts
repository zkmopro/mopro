// GENERATED LIB IMPORT PLACEHOLDER

try {
    var zkeyPath = "./test-vectors/circom/multiplier2_final.zkey"

    val input_str: String = "{\"b\":[\"5\"],\"a\":[\"3\"]}"

    // Generate proof
    var generateProofResult = generateCircomProof(zkeyPath, input_str, ProofLib.ARKWORKS)

    // Verify proof
    var isValid = verifyCircomProof(zkeyPath, generateProofResult, ProofLib.ARKWORKS)
    assert(isValid) { "Proof is invalid" }

    assert(generateProofResult.proof.a.x.isNotEmpty()) { "Proof is empty" }
    assert(generateProofResult.inputs.size > 0) { "Inputs are empty" }
    assert(generateProofResult.inputs == listOf("15", "3")) { "BN254 outputs mismatch" }

    // BLS12-381 zkey: only c is public
    val blsZkeyPath = "./test-vectors/circom/multiplier2_bls_final.zkey"
    val blsResult = generateCircomProof(blsZkeyPath, input_str, ProofLib.ARKWORKS)
    assert(blsResult.inputs == listOf("15")) { "BLS12-381 outputs mismatch" }
    assert(blsResult.proof.curve == "bls12381") { "Proof should use BLS12-381" }
    assert(verifyCircomProof(blsZkeyPath, blsResult, ProofLib.ARKWORKS)) { "BLS12-381 proof is invalid" }


} catch (e: Exception) {
    println(e)
    throw e
}
