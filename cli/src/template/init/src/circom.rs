use crate::MoproError;
use circom_prover::{
    prover::{
        circom::{
            Proof as CircomProverProof, CURVE_BLS12_381, CURVE_BN254, G1 as CircomProverG1,
            G2 as CircomProverG2,
        },
        ProofLib as CircomProverProofLib, PublicInputs,
    },
    CircomProver,
};
use num_bigint::BigUint;

//
// Data structures for Circom proof representation
//
#[derive(Debug, Clone)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct CircomProofResult {
    pub proof: CircomProof,
    pub inputs: Vec<String>,
}

#[derive(Debug, Clone, Default)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct G1 {
    pub x: String,
    pub y: String,
    pub z: String,
}

#[derive(Debug, Clone, Default)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct G2 {
    pub x: Vec<String>,
    pub y: Vec<String>,
    pub z: Vec<String>,
}

#[derive(Debug, Clone, Default)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct CircomProof {
    pub a: G1,
    pub b: G2,
    pub c: G1,
    pub protocol: String,
    pub curve: String,
}

#[derive(Debug, Clone, Default)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
pub enum ProofLib {
    #[default]
    Arkworks,
    Rapidsnark,
}

//
// `From` implementation for proof conversion
//
impl From<CircomProverProof> for CircomProof {
    fn from(proof: CircomProverProof) -> Self {
        CircomProof {
            a: proof.a.into(),
            b: proof.b.into(),
            c: proof.c.into(),
            protocol: proof.protocol,
            curve: proof.curve,
        }
    }
}

impl TryFrom<CircomProof> for CircomProverProof {
    type Error = MoproError;

    fn try_from(proof: CircomProof) -> Result<Self, Self::Error> {
        Ok(CircomProverProof {
            a: proof.a.try_into()?,
            b: proof.b.try_into()?,
            c: proof.c.try_into()?,
            protocol: proof.protocol,
            curve: proof.curve,
        })
    }
}

impl From<CircomProverG1> for G1 {
    fn from(g1: CircomProverG1) -> Self {
        G1 {
            x: g1.x.to_string(),
            y: g1.y.to_string(),
            z: g1.z.to_string(),
        }
    }
}

// Longest decimal string that fits in 381 bits.
const MAX_COORD_DIGITS: usize = 115;

fn parse_coord(value: &str) -> Result<BigUint, MoproError> {
    if value.is_empty()
        || value.len() > MAX_COORD_DIGITS
        || !value.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(MoproError::CircomError(
            "invalid proof coordinate: expected a decimal number of at most 115 digits".to_string(),
        ));
    }
    BigUint::parse_bytes(value.as_bytes(), 10)
        .ok_or_else(|| MoproError::CircomError("invalid proof coordinate".to_string()))
}

impl TryFrom<G1> for CircomProverG1 {
    type Error = MoproError;

    fn try_from(g1: G1) -> Result<Self, Self::Error> {
        Ok(CircomProverG1 {
            x: parse_coord(&g1.x)?,
            y: parse_coord(&g1.y)?,
            z: parse_coord(&g1.z)?,
        })
    }
}

impl From<CircomProverG2> for G2 {
    fn from(g2: CircomProverG2) -> Self {
        let x = vec![g2.x[0].to_string(), g2.x[1].to_string()];
        let y = vec![g2.y[0].to_string(), g2.y[1].to_string()];
        let z = vec![g2.z[0].to_string(), g2.z[1].to_string()];
        G2 { x, y, z }
    }
}

impl TryFrom<G2> for CircomProverG2 {
    type Error = MoproError;

    fn try_from(g2: G2) -> Result<Self, Self::Error> {
        let pair = |v: &[String]| -> Result<[BigUint; 2], MoproError> {
            match v {
                [a, b] => Ok([parse_coord(a)?, parse_coord(b)?]),
                _ => Err(MoproError::CircomError(
                    "invalid G2 coordinate: expected 2 elements".to_string(),
                )),
            }
        };
        Ok(CircomProverG2 {
            x: pair(&g2.x)?,
            y: pair(&g2.y)?,
            z: pair(&g2.z)?,
        })
    }
}

impl Into<CircomProverProofLib> for ProofLib {
    fn into(self) -> CircomProverProofLib {
        match self {
            ProofLib::Arkworks => CircomProverProofLib::Arkworks,
            ProofLib::Rapidsnark => CircomProverProofLib::Rapidsnark,
        }
    }
}

//
// Main functions for proof generation and verification
//

#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn generate_circom_proof(
    zkey_path: String,
    circuit_inputs: String,
    proof_lib: ProofLib,
) -> Result<CircomProofResult, MoproError> {
    let name = std::path::Path::new(zkey_path.as_str())
        .file_name()
        .ok_or_else(|| {
            MoproError::CircomError("failed to parse file name from zkey_path".to_string())
        })?;

    let witness_fn = crate::circom_get(name.to_str().unwrap()).ok_or_else(|| {
        MoproError::CircomError(format!("Unknown ZKEY: {}", name.to_string_lossy()))
    })?;

    let ret = CircomProver::prove(proof_lib.into(), witness_fn, circuit_inputs, zkey_path)
        .map_err(|e| MoproError::CircomError(format!("Generate Proof error: {}", e)))?;

    let (proof, pub_inputs) = match ret.proof.curve.as_ref() {
        CURVE_BN254 | CURVE_BLS12_381 => (ret.proof.into(), ret.pub_inputs.into()),
        _ => {
            return Err(MoproError::CircomError(format!(
                "Unsupported curve: {}",
                ret.proof.curve
            )))
        }
    };

    Ok(CircomProofResult {
        proof,
        inputs: pub_inputs,
    })
}

#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn verify_circom_proof(
    zkey_path: String,
    proof_result: CircomProofResult,
    proof_lib: ProofLib,
) -> Result<bool, MoproError> {
    let chosen_proof_lib = proof_lib.into();
    let proof = proof_result.proof.try_into()?;
    let pub_inputs = PublicInputs::parse_decimal(&proof_result.inputs)
        .map_err(|_| MoproError::CircomError("invalid public input".to_string()))?;
    CircomProver::verify(
        chosen_proof_lib,
        circom_prover::prover::CircomProof { proof, pub_inputs },
        zkey_path,
    )
    .map_err(|e| MoproError::CircomError(format!("Verification error: {}", e)))
}

#[macro_export]
macro_rules! set_circom_circuits {
    // Accept any number of (key, func) pairs
    ($(($key:expr, $func:expr)),+ $(,)?) => {

        // Adjust the path if these types live elsewhere
        use circom_prover::witness::WitnessFn;

        const CIRCOM_CIRCUITS: &[(&'static str, WitnessFn)] = &[
            $(
                ($key, $func),
            )+
        ];

        #[inline]
        pub(crate) fn circom_get(name: &str) -> Option<WitnessFn> {
            CIRCOM_CIRCUITS.iter()
                .find(|(k, _)| *k == name)
                .map(|(_, v)| *v)
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_proof_result() -> CircomProofResult {
        let g1 = G1 {
            x: "1".into(),
            y: "2".into(),
            z: "1".into(),
        };
        let g2 = G2 {
            x: vec!["1".into(), "2".into()],
            y: vec!["3".into(), "4".into()],
            z: vec!["1".into(), "0".into()],
        };
        CircomProofResult {
            proof: CircomProof {
                a: g1.clone(),
                b: g2,
                c: g1,
                protocol: "groth16".into(),
                curve: "bn128".into(),
            },
            inputs: vec!["6".into()],
        }
    }

    fn verify_err(result: CircomProofResult) -> String {
        match verify_circom_proof("missing.zkey".into(), result, ProofLib::Arkworks) {
            Err(MoproError::CircomError(msg)) => msg,
            other => panic!("expected CircomError, got {other:?}"),
        }
    }

    #[test]
    fn malformed_coordinate_is_an_error() {
        for bad in ["", "-1", "0x10", " 1", "12 ", &"9".repeat(116), "secret!"] {
            let mut r = valid_proof_result();
            r.proof.a.x = bad.to_string();
            assert!(!verify_err(r).contains("secret"));
        }
        let mut r = valid_proof_result();
        r.proof.b.x = vec!["1".into()];
        verify_err(r);
    }

    #[test]
    fn malformed_input_is_an_error() {
        let mut r = valid_proof_result();
        r.inputs = vec!["not-a-number-secret".to_string()];
        assert!(!verify_err(r).contains("secret"));
    }
}
