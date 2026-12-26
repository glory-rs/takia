# Releasing Takia

Use the gated release workflow below. Library, example and benchmark locks stay
local and ignored; generate and validate them without adding them to Git.

`release.json` is the explicit dependency order and namespace allowlist. Versions remain
the original fork versions, including platform/support packages with independent versions.

1. Choose an unpublished version, update `Cargo.toml` and the README dependency example,
   add reviewed notes in `releases/<version>.md`, and refresh the local Cargo.lock.
2. Run CI and validate the release plan with `python scripts/release.py` using Python 3.11
   or later. Commit the changes and tag the clean commit with the exact `takia-v<version>`
   printed by the script. Never move an existing tag.
3. Push the tag. Release reuses the full CI workflow before publishing dependency-first.
4. `CARGO_REGISTRY_TOKEN` must allow publishing and creation of these crate names.
5. Confirm registry versions and GitHub release artifacts before updating consumers.

Namespaced tags preserve inherited upstream tags without moving their historical references.
Already-published versions are never overwritten. Cross-target packages require the successful
platform jobs of the same Actions release run before host verification may be skipped.

On Windows, all Cargo homes, targets and compiler temporary files belong under D:/BuildCache.
Upstream changes are reviewed before integration into `main`.
