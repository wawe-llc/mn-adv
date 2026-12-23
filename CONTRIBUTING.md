# Contributing to mn-adv

Thank you for your interest in contributing to **mn-adv**!

## Licensing

Unless explicitly noted otherwise (such as the proprietary demo media in
`examples/mongolian-wind-demo/`), any contribution intentionally submitted for
inclusion in **mn-adv** shall be dual-licensed under **MIT OR Apache-2.0**,
without any additional terms or conditions.

## Policy & Checks Before Opening a PR

Please run the following checks locally before submitting changes:

```sh
python3 tools/check_oss_policy.py
cargo test --workspace
cargo check -p mn-adv-engine --bin mn-adv --target wasm32-unknown-unknown
```

## Asset & Font Rules

- Do **not** add unapproved font files to the repository. Only the three pinned
  SIL OFL 1.1 fonts verified by `tools/check_oss_policy.py` are allowed in the
  bundled demo.
- Do **not** commit third-party commercial plugin code, icons, SDKs, or
  proprietary game assets outside WAWE LLC's explicit demo directory.
