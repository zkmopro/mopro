use super::{circom::Circom, gnark::Gnark, halo2::Halo2, noir::Noir};
use crate::init::proving_system::{replace_test_bindings_lib_import, ProvingSystem};
use crate::{select::multi_select, style};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Adapter {
    Circom,
    Halo2,
    Noir,
    Gnark,
    NoneOfTheAbove,
}

pub(crate) const ADAPTERS: [Adapter; 5] = [
    Adapter::Circom,
    Adapter::Halo2,
    Adapter::Noir,
    Adapter::Gnark,
    Adapter::NoneOfTheAbove,
];

impl Adapter {
    pub fn as_str(&self) -> &'static str {
        match self {
            Adapter::Circom => "circom",
            Adapter::Halo2 => "halo2",
            Adapter::Noir => "noir",
            Adapter::Gnark => "gnark",
            Adapter::NoneOfTheAbove => "none of the above",
        }
    }

    pub fn all_strings() -> Vec<&'static str> {
        ADAPTERS.iter().map(|info| info.as_str()).collect()
    }

    pub fn from_idx(idx: usize) -> Self {
        ADAPTERS[idx]
    }
}

const BN254_BLOG_URL: &str = "https://zkmopro.org/blog/bn254-post-quantum-migration";

/// Notice for the selected adapters that use or may use BN254, or `None` if there are none.
/// The only place that decides which adapters are named.
pub fn bn254_warning(adapters: &[Adapter]) -> Option<String> {
    let names: Vec<&str> = [
        (Adapter::Noir, "Noir"),
        (Adapter::Halo2, "Halo2"),
        (Adapter::Gnark, "gnark"),
    ]
    .iter()
    .filter(|(adapter, _)| adapters.contains(adapter))
    .map(|(_, name)| *name)
    .collect();
    let circom = adapters.contains(&Adapter::Circom);

    // The CLI never reads zkeys, so the Circom line is conditional advice.
    let text = match (names.as_slice(), circom) {
        ([], false) => return None,
        ([], true) => "If your Circom zkey uses the BN254 curve, it is no longer considered safe. \
                       For now, switch to a BLS12-381 zkey and a prover that supports it, such as Arkworks."
            .to_string(),
        (names, circom) => {
            let (subject, verb) = match names {
                [only] => (only.to_string(), "uses"),
                [rest @ .., last] => (format!("{} and {}", rest.join(", "), last), "use"),
                [] => unreachable!(),
            };
            let mut text = format!(
                "{subject} {verb} the BN254 curve by default, which is no longer considered safe."
            );
            if circom {
                text.push_str(
                    " If your Circom zkey uses BN254, switch for now to a BLS12-381 zkey and a prover that supports it, such as Arkworks.",
                );
            }
            text
        }
    };
    Some(format!("{text} See {BN254_BLOG_URL}"))
}

static BN254_NOTICE_PRINTED: AtomicBool = AtomicBool::new(false);

/// Returns the notice only the first time it is non-empty for this `printed` flag.
fn bn254_notice_once(adapters: &[Adapter], printed: &AtomicBool) -> Option<String> {
    let warning = bn254_warning(adapters)?;
    (!printed.swap(true, Ordering::Relaxed)).then_some(warning)
}

/// Prints the BN254 notice at most once per process, so `construct`, `create` and
/// recursive `build_project` calls do not repeat it.
pub fn print_bn254_notice_once(adapters: &[Adapter]) {
    if let Some(notice) = bn254_notice_once(adapters, &BN254_NOTICE_PRINTED) {
        style::print_yellow(notice);
    }
}

pub struct AdapterSelector {
    pub adapters: Vec<Adapter>,
}

impl AdapterSelector {
    pub fn construct(selections: Vec<usize>) -> Self {
        let mut adapters: Vec<Adapter> = vec![];
        for s in selections {
            adapters.push(Adapter::from_idx(s));
        }
        Self { adapters }
    }

    pub fn select() -> Self {
        let adapters = multi_select(
            "Pick the adapters you want to use (multiple selection with space)",
            "No adapters selected. Use space to select an adapter or \"none of the above\" to skip",
            Adapter::all_strings(),
            vec![],
        );

        if adapters.contains(&(Adapter::NoneOfTheAbove as usize)) {
            style::print_yellow(
                "\"none of the above\" options apply, you can bring in additional Rust crates and define your own bindings to suit your needs.".to_string(),
            );
            return Self { adapters: vec![] };
        }

        Self {
            adapters: adapters
                .iter()
                .map(|&i| Adapter::from_idx(i))
                .collect::<Vec<Adapter>>(),
        }
    }

    pub fn dep_template(&self, cargo_toml_path: &str) -> anyhow::Result<()> {
        if self.contains(Adapter::Circom) {
            Circom::dep_template(cargo_toml_path)?;
        }
        if self.contains(Adapter::Halo2) {
            Halo2::dep_template(cargo_toml_path)?;
        }
        if self.contains(Adapter::Noir) {
            Noir::dep_template(cargo_toml_path)?;
        }
        if self.contains(Adapter::Gnark) {
            Gnark::dep_template(cargo_toml_path)?;
        }
        Ok(())
    }

    pub fn build_dep_template(&self, cargo_toml_path: &str) -> anyhow::Result<()> {
        if self.contains(Adapter::Circom) {
            Circom::build_dep_template(cargo_toml_path)?;
        }
        if self.contains(Adapter::Halo2) {
            Halo2::build_dep_template(cargo_toml_path)?;
        }
        if self.contains(Adapter::Noir) {
            Noir::build_dep_template(cargo_toml_path)?;
        }
        if self.contains(Adapter::Gnark) {
            Gnark::build_dep_template(cargo_toml_path)?;
        }
        Ok(())
    }

    pub fn dev_dep_template(&self, cargo_toml_path: &str) -> anyhow::Result<()> {
        if self.contains(Adapter::Circom) {
            Circom::dev_dep_template(cargo_toml_path)?;
        }
        if self.contains(Adapter::Halo2) {
            Halo2::dev_dep_template(cargo_toml_path)?;
        }
        if self.contains(Adapter::Noir) {
            Noir::dev_dep_template(cargo_toml_path)?;
        }
        if self.contains(Adapter::Gnark) {
            Gnark::dev_dep_template(cargo_toml_path)?;
        }
        Ok(())
    }

    pub fn lib_template(&self, lib_rs_path: &str) -> anyhow::Result<()> {
        if self.contains(Adapter::Circom) {
            Circom::lib_template(lib_rs_path)?;
        } else {
            Circom::lib_stub_template(lib_rs_path)?;
        }

        if self.contains(Adapter::Halo2) {
            Halo2::lib_template(lib_rs_path)?;
        } else {
            Halo2::lib_stub_template(lib_rs_path)?;
        }

        if self.contains(Adapter::Noir) {
            Noir::lib_template(lib_rs_path)?;
        } else {
            Noir::lib_stub_template(lib_rs_path)?;
        }

        if self.contains(Adapter::Gnark) {
            Gnark::lib_template(lib_rs_path)?;
        } else {
            Gnark::lib_stub_template(lib_rs_path)?;
        }
        Ok(())
    }

    pub fn build_template(&self, build_rs_path: &str) -> anyhow::Result<()> {
        if self.contains(Adapter::Circom) {
            Circom::build_template(build_rs_path)?;
        }
        if self.contains(Adapter::Halo2) {
            Halo2::build_template(build_rs_path)?;
        }
        if self.contains(Adapter::Noir) {
            Noir::build_template(build_rs_path)?;
        }
        if self.contains(Adapter::Gnark) {
            Gnark::build_template(build_rs_path)?;
        }
        Ok(())
    }

    pub fn build_bindings_lib(
        &self,
        bindings_lib_path: &str,
        project_name: &str,
    ) -> anyhow::Result<()> {
        if self.contains(Adapter::Circom) {
            Circom::build_bindings_lib(bindings_lib_path, project_name)?;
        }
        if self.contains(Adapter::Halo2) {
            Halo2::build_bindings_lib(bindings_lib_path, project_name)?;
        }
        if self.contains(Adapter::Noir) {
            Noir::build_bindings_lib(bindings_lib_path, project_name)?;
        }
        if self.contains(Adapter::Gnark) {
            Gnark::build_bindings_lib(bindings_lib_path, project_name)?;
        }
        // copy ffi bindings test
        let ffi_bindings_dir_path = format!("{}/{}", bindings_lib_path, "ffi");
        replace_test_bindings_lib_import(ffi_bindings_dir_path.as_str(), project_name)?;
        Ok(())
    }

    pub fn contains(&self, adapter: Adapter) -> bool {
        self.adapters.contains(&adapter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const URL: &str = "See https://zkmopro.org/blog/bn254-post-quantum-migration";

    #[test]
    fn no_notice_without_bn254_or_circom() {
        assert_eq!(bn254_warning(&[]), None);
        assert_eq!(bn254_warning(&[Adapter::NoneOfTheAbove]), None);
    }

    #[test]
    fn single_adapter_uses_singular_verb() {
        assert_eq!(
            bn254_warning(&[Adapter::Noir]).unwrap(),
            format!(
                "Noir uses the BN254 curve by default, which is no longer considered safe. {URL}"
            )
        );
    }

    #[test]
    fn two_adapters() {
        assert_eq!(
            bn254_warning(&[Adapter::Noir, Adapter::Gnark]).unwrap(),
            format!(
                "Noir and gnark use the BN254 curve by default, which is no longer considered safe. {URL}"
            )
        );
    }

    #[test]
    fn three_adapters_ignore_input_order() {
        let expected = format!(
            "Noir, Halo2 and gnark use the BN254 curve by default, which is no longer considered safe. {URL}"
        );
        assert_eq!(
            bn254_warning(&[Adapter::Noir, Adapter::Halo2, Adapter::Gnark]).unwrap(),
            expected
        );
        assert_eq!(
            bn254_warning(&[Adapter::Gnark, Adapter::Halo2, Adapter::Noir]).unwrap(),
            expected
        );
    }

    #[test]
    fn circom_only() {
        assert_eq!(
            bn254_warning(&[Adapter::Circom]).unwrap(),
            format!(
                "If your Circom zkey uses the BN254 curve, it is no longer considered safe. For now, switch to a BLS12-381 zkey and a prover that supports it, such as Arkworks. {URL}"
            )
        );
    }

    #[test]
    fn circom_with_noir() {
        assert_eq!(
            bn254_warning(&[Adapter::Circom, Adapter::Noir]).unwrap(),
            format!(
                "Noir uses the BN254 curve by default, which is no longer considered safe. If your Circom zkey uses BN254, switch for now to a BLS12-381 zkey and a prover that supports it, such as Arkworks. {URL}"
            )
        );
    }

    #[test]
    fn circom_with_all_bn254_adapters() {
        assert_eq!(
            bn254_warning(&[
                Adapter::Gnark,
                Adapter::Circom,
                Adapter::Halo2,
                Adapter::Noir,
                Adapter::NoneOfTheAbove,
            ])
            .unwrap(),
            format!(
                "Noir, Halo2 and gnark use the BN254 curve by default, which is no longer considered safe. If your Circom zkey uses BN254, switch for now to a BLS12-381 zkey and a prover that supports it, such as Arkworks. {URL}"
            )
        );
    }

    #[test]
    fn notice_prints_once_per_flag() {
        let printed = AtomicBool::new(false);
        assert_eq!(bn254_notice_once(&[], &printed), None);
        assert!(bn254_notice_once(&[Adapter::Noir], &printed).is_some());
        assert_eq!(bn254_notice_once(&[Adapter::Noir], &printed), None);
        assert_eq!(bn254_notice_once(&[Adapter::Circom], &printed), None);
    }
}
