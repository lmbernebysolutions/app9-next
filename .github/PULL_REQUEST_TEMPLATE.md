## Related Issue (optional)

<!-- Track 1 (direct PRs welcome): narrow bug fixes, localized platform fixes, focused perf/diagnostics fixes, tests, docs, and lightweight host adapters. Keep no more than 3 open PRs at a time per contributor. -->
<!-- Track 2 (queued for consolidation by default): large features, new backends, core trait/safety/session/mcp/IPC changes, or new dependencies. Prefer opening an Issue, repro, or small prototype first; absorbed work keeps Co-authored-by and release-notes credit. Link an aligned accepted Issue if one exists (e.g., Fixes #123). -->
Issue: 

## Summary

<!-- Describe what changed and why in your own words. Keep each PR focused on a single concern. -->

## Verification

- **Real hardware / repro** (OS, display/compositor, before vs. after result):
- **Automated checks** (`cargo fmt --all --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`):
- **Unverified** (anything you could not test on your machine):

## AI Assistance

<!-- AI-assisted code is welcome for focused verified changes. Write "None", or briefly note the tool/model used and what was tested. Write PR descriptions and review replies in your own words. -->

## Checklist

- [ ] Change stays focused on a single concern (within 3 open PRs per contributor), links an aligned Issue/Discussion for major changes, reuses existing trait hooks where available, keeps safety/confirmation defaults fail-closed, and notes any core trait, IPC compatibility, docs/disclosure, or new-dependency trade-offs (including binary-size impact) above.
- [ ] Automated checks (`fmt`, `clippy`, `test`) and relevant reproduction or real-hardware verification passed before opening this PR.
- [ ] If AI tools were used, I noted the tool/model and what was tested above, and wrote this summary in my own words.
- [ ] Diff contains no secrets, unrelated formatting/refactors, or license-incompatible dependencies (`MIT OR Apache-2.0`).
