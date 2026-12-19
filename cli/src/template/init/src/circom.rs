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

fn parse_inputs(inputs: &[String]) -> Result<PublicInputs, MoproError> {
    PublicInputs::parse_decimal(inputs)
        .map_err(|_| MoproError::CircomError("invalid public input".to_string()))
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
    let pub_inputs = parse_inputs(&proof_result.inputs)?;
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

    fn err_msg<T>(r: Result<T, MoproError>) -> String {
        match r {
            Err(MoproError::CircomError(msg)) => msg,
            _ => panic!("expected CircomError"),
        }
    }

    fn g1(x: &str) -> G1 {
        G1 {
            x: x.into(),
            y: "2".into(),
            z: "1".into(),
        }
    }

    fn g2(x: Vec<String>) -> G2 {
        G2 {
            x,
            y: vec!["3".into(), "4".into()],
            z: vec!["1".into(), "0".into()],
        }
    }

    #[test]
    fn parse_coord_accepts_a_115_digit_value() {
        let max = "9".repeat(115);
        assert_eq!(parse_coord(&max).unwrap().to_string(), max);
    }

    #[test]
    fn parse_coord_rejects_malformed_values() {
        for bad in ["", "-1", "+1", "0x10", " 1", "1 ", "1_0", &"9".repeat(116)] {
            err_msg(parse_coord(bad));
        }
        assert!(!err_msg(parse_coord("secret")).contains("secret"));
    }

    #[test]
    fn proof_conversion_rejects_bad_coordinates() {
        let proof = |a: G1, b: G2| CircomProof {
            a,
            b,
            c: g1("1"),
            protocol: "groth16".into(),
            curve: "bn128".into(),
        };
        let ok_g2 = g2(vec!["1".into(), "2".into()]);
        assert!(CircomProverProof::try_from(proof(g1("1"), ok_g2.clone())).is_ok());
        assert!(CircomProverProof::try_from(proof(g1("1x"), ok_g2)).is_err());
        assert!(CircomProverProof::try_from(proof(g1("1"), g2(vec!["1".into()]))).is_err());
        assert!(CircomProverProof::try_from(proof(
            g1("1"),
            g2(vec!["1".into(), "2".into(), "3".into()])
        ))
        .is_err());
    }

    #[test]
    fn verify_returns_an_error_for_every_malformed_field() {
        let good = || CircomProofResult {
            proof: CircomProof {
                a: g1("1"),
                b: g2(vec!["1".into(), "2".into()]),
                c: g1("1"),
                protocol: "groth16".into(),
                curve: "bn128".into(),
            },
            inputs: vec!["6".into()],
        };
        let corrupt: [fn(&mut CircomProofResult); 9] = [
            |r| r.proof.a.x = "bad".into(),
            |r| r.proof.a.y = "bad".into(),
            |r| r.proof.a.z = "bad".into(),
            |r| r.proof.b.x[0] = "bad".into(),
            |r| r.proof.b.y[1] = "bad".into(),
            |r| r.proof.b.z[0] = "bad".into(),
            |r| r.proof.c.x = "bad".into(),
            |r| r.proof.c.y = "bad".into(),
            |r| r.inputs[0] = "bad".into(),
        ];
        for (i, f) in corrupt.iter().enumerate() {
            let mut result = good();
            f(&mut result);
            let msg = err_msg(verify_circom_proof(
                "missing.zkey".into(),
                result,
                ProofLib::Arkworks,
            ));
            // A missing zkey also fails, but with a "Verification error".
            assert!(!msg.starts_with("Verification error"), "case {i}: {msg}");
        }
    }

    #[test]
    fn parse_inputs_rejects_malformed_values() {
        assert!(parse_inputs(&["6".to_string()]).is_ok());
        let msg = err_msg(parse_inputs(&["not-a-number-secret".to_string()]));
        assert!(!msg.contains("secret"));
        assert!(parse_inputs(&["".to_string()]).is_err());
        assert!(parse_inputs(&["-1".to_string()]).is_err());
    }
}
