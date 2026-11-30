# Versioning and release

Nothing resolves or releases from a moving branch: `main` is an integration branch.

1. Changes land through squash-merged pull requests with Conventional Commit titles (`feat:`,
   `fix:`, `chore:`, `feat!:` or `BREAKING CHANGE:` for majors).
2. `release.yml` (release-please) maintains a release pull request. Merging it writes
   `CHANGELOG.md`, bumps `.release-please-manifest.json`, tags `vX.Y.Z` and creates the GitHub release
   as a draft.
3. The release run builds every platform in parallel, fetches and verifies every Component's
   ghcr.io package for every platform (`PARTS.json`), attaches the packages, checksums, SBOM and
   build provenance, and only then publishes the draft. A release is never visible without its
   files. The test suite is not part of the release run: it gates the release pull request and
   runs again on `main`.

SemVer: before 1.0 a minor bump is the breaking lever (`bump-minor-pre-major`).

Each release pins exact component revisions through the submodule pointers; the release notes
list them. Reusable workflows and actions are pinned by full commit SHA with the tag in a
trailing comment; Renovate bumps both together.
