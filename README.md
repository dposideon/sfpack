# sfpack

Streaming File Encryption + Compression Toolkit (Rust)

⚠️ **Status: Active Development**

This project is actively being developed. Core cryptographic 
  and streaming primitives are implemented. CLI surface and 
  integration testing are currently being expanded.

---

## Overview

`sfpack` is a streaming file transformation CLI written in Rust. It
dynamically composes encryption, compression, and archive layers based on
file extensions and metadata.

The system is built around trait-based `Read`/`Write` composition, allowing
arbitrarily large files to be processed without full buffering.

Primary goals:

- Streaming-first architecture
- Forward-compatible custom file format
- Explicit cryptographic design
- Composable IO pipelines
- Production-oriented reliability

---

## Implemented Components

### Encryption

- AES-256-GCM-SIV (authenticated encryption)
- Argon2 password-based key derivation
- Secure password input (`rpassword`)
- Custom file header format containing:
  - Magic bytes
  - Flags (encrypted / archive / KDF)
  - Compression type
  - Salt
  - Filename length
- Designed for format versioning and forward compatibility

Encryption is implemented via custom `Read`/`Write` integrations so it
composes naturally with other IO layers.

---

### Compression & Archive Support

- Extension-based filename parsing (e.g. `.tar.xz`, `.gz`)
- Dynamic pipeline construction such as:

- Streaming compression/decompression
- Tar archive handling
- No full-file memory loading

---

## Architecture

The core design pattern is **extension-driven pipeline construction**:

1. The filename is lexed for extensions.
2. A transformation stack is determined.
3. `Read` / `Write` layers are composed dynamically.
4. All transformations operate in a streaming manner.

Conceptual flow:

The custom file header is written before payload data and includes all
metadata necessary to safely reconstruct the transformation pipeline.

---

## Current State

Implemented:

- Header serialization / deserialization
- Encryption + decryption pipeline
- Argon2 key derivation
- Compression layers
- Archive integration
- Core streaming abstractions

In Progress:

- Unified CLI interface
- Integration tests across transformation combinations
- Expanded `#[cfg(test)]` coverage
- Error ergonomics
- Performance benchmarking
- Formal file format documentation

---

## Security Notes

This project uses established cryptographic primitives:

- AES-256-GCM-SIV
- Argon2

No custom cryptographic algorithms are implemented. Custom logic is limited
to file format structure and IO composition.

---

## Roadmap

- [ ] Stabilize CLI surface (v0.1.0-alpha)
- [ ] Integration test matrix for transformation combinations
- [ ] Improve error reporting
- [ ] Add format versioning support
- [ ] Benchmark large file performance
- [ ] Publish formal header specification

---

## Motivation

This tool was built to provide:

- Secure archival of personal data
- Explicit control over file format compatibility
- A composable alternative to chaining multiple shell utilities
- An exploration of Rust’s IO and trait system

It is being developed incrementally with the goal of long-term production use.
