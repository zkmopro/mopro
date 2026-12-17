import Foundation
// GENERATED LIB IMPORT PLACEHOLDER

do {
    let zkeyPath = "../../../test-vectors/circom/multiplier2_final.zkey"

    // Prepare inputs
    var inputs = [String: [String]]()
    let a = 3
    let b = 5
    let c = a * b
    inputs["a"] = [String(a)]
    inputs["b"] = [String(b)]
    let input_str: String = (try? JSONSerialization.data(withJSONObject: inputs, options: .prettyPrinted)).flatMap {
        String(data: $0, encoding: .utf8)
    } ?? ""

    // Expected outputs
    let outputs: [String] = [String(c), String(a)]

    // Generate Proof
    let generateProofResult = try generateCircomProof(
        zkeyPath: zkeyPath, circuitInputs: input_str, proofLib: ProofLib.arkworks)
    assert(!generateProofResult.proof.a.x.isEmpty, "Proof should not be empty")

    // Verify Proof
    assert(
        outputs == generateProofResult.inputs,
        "Circuit outputs mismatch the expected outputs")

    let isValid = try verifyCircomProof(zkeyPath: zkeyPath, proofResult: generateProofResult, proofLib: ProofLib.arkworks)
    assert(isValid, "Proof verification should succeed")

    assert(generateProofResult.proof.a.x.count > 0, "Proof should not be empty")
    assert(generateProofResult.inputs.count > 0, "Inputs should not be empty")

    // BLS12-381 zkey: only c is public
    let blsZkeyPath = "../../../test-vectors/circom/multiplier2_bls_final.zkey"
    let blsResult = try generateCircomProof(
        zkeyPath: blsZkeyPath, circuitInputs: input_str, proofLib: ProofLib.arkworks)
    assert(blsResult.inputs == [String(c)], "BLS12-381 circuit outputs mismatch the expected outputs")
    assert(blsResult.proof.curve == "bls12381", "Proof should use BLS12-381")
    let isBlsValid = try verifyCircomProof(zkeyPath: blsZkeyPath, proofResult: blsResult, proofLib: ProofLib.arkworks)
    assert(isBlsValid, "BLS12-381 proof verification should succeed")

} catch let error as MoproError {
    print("MoproError: \(error)")
    throw error
} catch {
    print("Unexpected error: \(error)")
    throw error
}
