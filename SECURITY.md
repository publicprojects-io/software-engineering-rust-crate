# Security policy

## Supported versions

Security fixes are made on the latest released minor version. Older versions
may be asked to upgrade before a fix is provided.

## Reporting a vulnerability

Do not open a public issue for a suspected vulnerability. Use GitHub's
**Security → Report a vulnerability** form for this repository. Include the
affected version, a minimal reproduction, impact, and any suggested remedy.

The maintainers aim to acknowledge a report within 7 days, provide an initial
assessment within 14 days, and coordinate disclosure after a fix is available.
These are response targets rather than contractual guarantees.

Please allow a reasonable remediation period before public disclosure. Good
faith research and reports that avoid privacy violations, data destruction,
and service disruption are welcome.

## Release verification

Tagged releases include SHA-256 checksums and a GitHub build-provenance
attestation for the packaged crate. Verify a downloaded crate with:

```sh
gh attestation verify software-engineering-<version>.crate \
  --repo publicprojects-io/software-engineering-rust-crate
```

## Cryptographic inventory

Per [`spec/post-quantum-cryptography/index.md`](spec/post-quantum-cryptography/index.md),
`software-engineering` is a pure calculation library with no TLS, HTTP, SSH,
database, networking, or cryptographic primitives in its source code or runtime
dependency graph. Its sole direct runtime dependency is `rusty-money` (which
brings `rust_decimal`, `num-traits`, and `arrayvec` at runtime).

- **In-crate cryptographic surface:** None. No key exchange, encryption,
  signing, hashing, or certificate handling is performed by this crate.
- **Policy enforcement:** `deny.toml` bans `ring` explicitly, and
  `bin/check-structure` (run in `bin/ci` and `release.yml`) inspects
  `cargo tree --edges normal --prefix none` so adding an unexpected
  cryptographic runtime dependency fails CI (Rule 11).
- **Out-of-scope / downstream surfaces:** Transport security, storage
  encryption, and key management belong to the deploying application and
  environment. Release provenance attestations and package hosting rely on
  GitHub and `crates.io`. In accordance with Rule 12 of
  `spec/post-quantum-cryptography/index.md`, this document makes no unverified
  claims about downstream or platform post-quantum properties.
