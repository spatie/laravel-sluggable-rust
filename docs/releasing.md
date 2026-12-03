---
title: Releasing
weight: 11
---

The initial crate release is 0.1.0. All subsequent releases must be the next patch, starting with 0.1.1. Major, minor, prerelease, skipped patch and repeated versions are rejected by the release workflow before registry authentication.

## Release a patch

After release authorization, update Cargo.toml, Cargo.lock and CHANGELOG.md. Run the [quality checks](testing), require green CI, and merge to `main`. A maintainer or administrator tags the reviewed commit with `v` followed by the exact manifest version and pushes that tag.

Publishing runs automatically from `v*` tags, without a required reviewer. The `release` environment allows only those tags, disables administrator bypass, and has no required reviewers. An active tag ruleset restricts tag creation, updates and deletion to maintainers and administrators. Run `python3 scripts/setup-github.py` to verify these settings without replacing existing conflicting protections.

The workflow checks that the tagged commit belongs to `main`, that the tag matches the manifest, and that the version is the next stable patch above the highest registry version, including yanked versions. Registry failures stop the release. There is no manual dispatch trigger.

It tests the package and verifies the crate archive with the SQLite feature before authentication. `rust-lang/crates-io-auth-action@v1` exchanges GitHub OIDC credentials for a short-lived crates.io token. No long-lived registry token is stored in GitHub Actions.

## Trusted publisher

The crates.io publisher is scoped to repository owner `spatie`, repository `laravel-sluggable-rust`, workflow `release.yml`, environment `release`. The organizational crate owner is `github:spatie:crates`.

Trusted publishing cannot create a new crate. Initial publication requires explicit authorization and a local crates.io token. Every new crate needs its own trusted-publisher registration after that first publication.
