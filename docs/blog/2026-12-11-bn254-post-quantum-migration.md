---
slug: bn254-post-quantum-migration
title: "BN254 Is No Longer Safe: What It Means for Mopro Apps"
authors:
  name: Mopro Team
  title: Mopro maintainers
  url: https://github.com/zkmopro
  image_url: https://github.com/zkmopro.png
tags: [security, post-quantum, bn254, client-side proving, zkp]
---

## TL;DR

The Ethereum Foundation (EF) recently warned that the [BN254 elliptic curve should be treated as insecure, even against attackers without a quantum computer](https://blog.ethereum.org/2026/12/06/bn254-security-warning). Since every Mopro adapter (Circom, Halo2, Noir, and gnark) uses BN254 by default, this advisory affects the broader Mopro ecosystem.

While no public attack exists yet, current evidence suggests a well-funded attacker could forge fake proofs that verifiers would accept. However, the zero-knowledge property remains intact, meaning users' private inputs remain confidential.

As a temporary defense, the Mopro team is switching the default curve from BN254 to BLS12-381 for adapters that support it, starting with Circom. For the remaining adapters, updates will be rolled out as soon as their upstream teams release secure alternatives. In the medium term, all adapters are expected to migrate to cryptosystems in line with the recent [NSA Advisory on the Immediate Transition to Post-Quantum Cryptography](https://www.nsa.gov/Press-Room/Press-Releases-Statements/Press-Release-View/Article/4662430/nsa-advises-immediate-transition-to-post-quantum-cryptography-to-protect-nation/), with Mopro integrating those upgrades as quickly as possible.

## Scope of affected apps

Any application using a Mopro adapter with its default settings is affected. Applications built on Circom can be mitigated immediately by changing the curve configuration to prove on BLS12-381 with arkworks. 

Because Noir, Halo2, and gnark do not currently support a simple curve switch, developers using these tools should prepare to upgrade to patched upstream releases once available, or evaluate alternative proving systems in the interim. Even though there is no active exploit today, deploying new high-value applications on BN254 is not recommended.

## What's at risk, and what isn't

The primary danger is **fake proofs**. An entity that breaks BN254 can recover the secret left over from the trusted setup and generate proofs for false statements that still pass verification. This risk applies to any new proofs accepted by a verifier moving forward.

However, **users' secrets remain safe**. A zero-knowledge proof reveals nothing about its private inputs, even to an attacker who has completely broken the underlying curve.

Additionally, **signatures inside circuits are unaffected**. Elements such as passport, DKIM, and wallet signatures rely on cryptographic keys held by their original issuers, and switching Mopro adapters does not alter how those signatures function. 

## Suggested actions for now

Immediate next steps depend on the assets or guarantees protected by the proofs:

- **High-value apps (funds, token unlocks, or limited valuables):** Applications relying on a non-upgradeable verifier should have their exposure limited immediately. Recommended measures include capping the extractable value per proof, adding strict rate limits on requests, and requiring an independent second check, such as secure hardware approval (similar to [Aztec's Oxide model](https://crypto.news/vitalik-buterin-backs-aztecs-security-model-after-ethereums-bn254-warning/)). Projects should also publish clear exit instructions for users and warn them against fake "recovery" scams.
- **Medium-stakes apps (identity, attestations, or voting):** Smart contract verifiers should remain upgradeable. Maintainers should add a secondary safeguard, such as an allowlist or an extra signature check, and plan to migrate once Mopro's post-quantum (PQ) adapters are released.
- **Low-stakes apps (demos, games, or internal testing):** Development can continue as normal, with migration deferred until the new PQ adapters are ready.

## Roadmap

The Mopro team is taking a phased approach to secure the stack:

1. **Immediate Circom updates:** Updating the default curve configuration in the Circom adapter to BLS12-381, including full support for witness generation via arkworks and [rapidsnark](https://github.com/iden3/rapidsnark/pull/51).
2. **EVM verifier templates:** Adopting [snarkjs](https://github.com/iden3/snarkjs/pull/646)'s updated verifier template once ready, which leverages Ethereum's native BLS12-381 support ([EIP-2537](https://eips.ethereum.org/EIPS/eip-2537)).
3. **Developer warnings and upstream tracking:** Adding clear compiler and runtime warnings when developers initialize Noir, Halo2, or gnark with vulnerable defaults, and integrating their post-quantum releases as soon as they become available.
4. **Long-term post-quantum alignment:** Aligning the long-term roadmap with the Ethereum Foundation's PQAI initiative, including [the targeted Hegotá Mainnet release in 2027](https://blog.ethereum.org/2026/12/08/pqai-2), while working to minimize the higher on-chain gas costs associated with hash-based verification.

## Get involved

Teams operating applications using Mopro with real value at stake are encouraged to contact the maintainers on [Telegram](https://t.me/zkmopro) or [GitHub](https://github.com/zkmopro/mopro) with details regarding which adapter and platforms are used, whether proofs are verified on-chain, and the approximate value a proof unlocks. This feedback will help prioritize which PQ adapter is built first. Benchmarks and code contributions are also welcome.
