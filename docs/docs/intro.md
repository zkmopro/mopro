---
sidebar_position: 1
---

# 🛠️ Introducing Mopro: The Mobile Prover Toolkit

**Mopro** is a developer toolkit designed to make building **mobile-native ZK apps** easier, faster, and more accessible. Whether you're a ZK protocol author, a mobile app developer, or a Rust engineer exploring zero-knowledge proofs, Mopro provides a streamlined workflow to bring your ideas to mobile devices.

## 🚀 What Is Mopro?

Mopro simplifies the development of mobile-native apps by offering:

-   `mopro-ffi` **simplifies** the manual FFI setup process and enables a **modular** approach to proving systems.
-   A powerful **CLI** to scaffold, build, and update projects
-   Prebuilt **templates** for iOS, Android, React Native, and Flutter
-   Clear, step-by-step **documentation** to guide developers at every stage
-   Cross-platform–friendly **Rust tooling** for building native apps

Our goal is to remove the friction from mobile ZK app development—so you can focus on your product, not the plumbing.

## ⚡ Why Mobile-Native?

Mobile-native apps offer several key advantages:

-   **Up to 10× performance boost** compared to browser-based ZK applications. See our [**benchmarks**](performance) for detailed comparisons.
-   **Seamless user experience** and deep integration with device capabilities — including biometrics 🫆, GPS 📍, NFC 💳, camera 📸, photo gallery 🌅, Bluetooth 🛜, and push notifications 🔔.
-   **Offline readiness** and improved reliability in real-world usage.

These benefits help bring your ZK protocol to a broader, more mainstream audience with better performance and usability.

## 🔧 How It Works

Mopro encapsulates each proving system within a Rust-based **adapter**, providing a unified interface for zero-knowledge proof generation across different backends (e.g., **Circom**, **Noir**, **Halo2**...etc).

Using multiple FFI frameworks — including [UniFFI](https://github.com/mozilla/uniffi-rs), [flutter_rust_bridge](https://github.com/fzyzcjy/flutter_rust_bridge), and [uniffi-bindgen-react-native](https://github.com/jhugman/uniffi-bindgen-react-native) — Mopro automatically generates native bindings for **Swift (iOS)**, **Kotlin (Android)**, **Flutter**, and **React Native**. These bindings can then be integrated easily using the provided platform-specific templates.

## 🏗️ Architecture Overview

The interactive diagram below shows the complete mopro architecture, illustrating how different components interact across the entire stack. You can zoom and pan around the diagram, and hover over components to learn more about their role in the system.

import ArchitectureDiagram from '@site/src/components/ArchitectureDiagram';

<ArchitectureDiagram />

## 👩‍💻 Who It's For

### 📱 ZK Mobile App Developers

Get a full-stack monorepo template that handles Rust bindings, mobile UIs, and proof generation. Just follow the `mopro` CLI to bootstrap your app from zero to working prototype. See [**Getting Started**](getting-started).

### 🔐 ZK Protocol Developers

Don't want to maintain a full app? No problem. Mopro helps you ship production-ready **mobile SDKs** for your protocol, making it easier for others to integrate your tech.

See Mopro Bindings for Multiplatform

-   [`mopro-kotlin-package`](https://github.com/zkmopro/mopro-kotlin-package): Kotlin bindings for Android.
-   [`mopro-swift-package`](https://github.com/zkmopro/mopro-swift-package): Swift bindings for iOS.
-   [`mopro-react-native-package`](https://github.com/zkmopro/mopro-react-native-package): A React Native wrapper.
-   [`mopro_flutter_package`](https://github.com/zkmopro/mopro_flutter_package): Flutter bindings for Dart-based apps.

### 📲 Mobile Developers

Easily consume ZK SDKs via familiar package managers like **CocoaPods**, **Gradle**, **npm**, or **pub.dev**. No Rust knowledge required.

### 🦀 Rust Developers

Mopro supports various ZK backends—even those not originally written in Rust—via **wrapper** crates.

Examples include

-   [`circom-prover`](https://github.com/zkmopro/circom-prover)
-   [`witnesscalc_adapter`](https://github.com/zkmopro/witnesscalc_adapter/tree/main/witnesscalc_adapter)
-   [`rust-rapidsnark`](https://github.com/zkmopro/rust-rapidsnark/tree/main)
-   [`noir-rs`](https://github.com/zkmopro/noir-rs).

## ⚙️ GPU Acceleration

Mopro also focuses on **mobile-native GPU acceleration**, enabling client-side devices to leverage their GPUs to speed up operations like **MSM (Multi-Scalar Multiplication)** during proof generation. This significantly improves performance for ZK proving on mobile.

See implementation details and updates in [**gpu-acceleration**](https://github.com/zkmopro/gpu-acceleration).

## 📚 Learn More About Mopro

Explore the full ecosystem, documentation, and community resources:

-   📱 Main GitHub Repository: https://github.com/zkmopro/mopro
-   💡 Example Projects: https://zkmopro.org/docs/projects
-   💬 Community & Talks: https://zkmopro.org/docs/community
-   📰 Blog: https://zkmopro.org/blog
