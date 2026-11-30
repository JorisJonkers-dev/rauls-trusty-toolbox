#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# Fetches the program package of every Component at the version its submodule pins, for every platform the Toolbox
# ships, from ghcr.io (ADR-0017), checks each one, and writes PARTS.json: which Component versions a raul release is
# made of and the package of each per platform, by digest (ADR-0026).
#
# A package is ghcr.io/jorisjonkers-dev/<component>:<version>-<target>, one OCI artifact with exactly one archive layer.
# It is accepted only when:
#   - the tag resolves, anonymously, to a manifest whose own SHA-256 is the digest the registry reports;
#   - the manifest has exactly one layer, and the file pulled by that manifest digest hashes to the layer's digest;
#   - `gh attestation verify` finds a build provenance attestation for that digest, signed by a workflow of the
#     Component's own repository on a GitHub-hosted runner.
# The pull is by digest, never by tag, so what is checked is what is recorded.
#
# Usage: scripts/component-packages.sh fetch OUT RAUL_VERSION [--allow-missing]
#          writes OUT/PARTS.json and OUT/packages/<component>/<target>/<file>; any package missing or failing a check
#          fails the run, unless --allow-missing (the dry run), which reports it as a warning and leaves it out.
#        scripts/component-packages.sh --self-test
# Needs oras, gh (with GH_TOKEN), jq, and sha256sum or shasum.
set -euo pipefail

COMPONENTS="nv-rs nvmod-rs loot-rs lodwright-rs ttwright-rs"
TARGETS="x86_64-unknown-linux-gnu x86_64-pc-windows-msvc universal-apple-darwin"
REGISTRY="${COMPONENT_REGISTRY:-ghcr.io/jorisjonkers-dev}"
OWNER=JorisJonkers-dev

sha256() { if command -v sha256sum >/dev/null; then sha256sum "$1" | awk '{print $1}'; else shasum -a 256 "$1" | awk '{print $1}'; fi; }

# check_package COMPONENT VERSION TARGET DIR: pulls and checks one package into DIR; prints one JSON object.
check_package() {
  local c="$1" v="$2" t="$3" dir="$4" ref digest manifest layers layer file got
  ref="$REGISTRY/$c:$v-$t"
  mkdir -p "$dir"
  oras manifest fetch "$ref" >"$dir/manifest.json" 2>"$dir/oras.err" || { echo "$ref: not found ($(tr '\n' ' ' <"$dir/oras.err"))"; return 1; }
  digest="$(oras resolve "$ref")"
  manifest="sha256:$(sha256 "$dir/manifest.json")"
  [ "$digest" = "$manifest" ] || { echo "$ref: the registry says $digest, the manifest hashes to $manifest"; return 1; }
  layers="$(jq '.layers | length' "$dir/manifest.json")"
  [ "$layers" = 1 ] || { echo "$ref: $layers layers, expected exactly one archive"; return 1; }
  layer="$(jq -r '.layers[0].digest' "$dir/manifest.json")"
  file="$(jq -r '.layers[0].annotations["org.opencontainers.image.title"] // empty' "$dir/manifest.json")"
  case "$file" in "" | */* | .*) echo "$ref: the layer has no plain file name ('$file')"; return 1 ;; esac
  oras pull "$REGISTRY/$c@$digest" -o "$dir/pull" >/dev/null 2>"$dir/oras.err" || { echo "$ref: pull by digest failed ($(tr '\n' ' ' <"$dir/oras.err"))"; return 1; }
  [ -f "$dir/pull/$file" ] || { echo "$ref: the pull did not produce $file"; return 1; }
  got="sha256:$(sha256 "$dir/pull/$file")"
  [ "$got" = "$layer" ] || { echo "$ref: $file hashes to $got, the manifest says $layer"; return 1; }
  gh attestation verify "oci://$REGISTRY/$c@$digest" --repo "$OWNER/$c" --signer-repo "$OWNER/$c" \
    --deny-self-hosted-runners >/dev/null 2>"$dir/attest.err" \
    || { echo "$ref: no valid provenance attestation from $OWNER/$c ($(tr '\n' ' ' <"$dir/attest.err"))"; return 1; }
  mv "$dir/pull/$file" "$dir/$file"
  rm -rf "$dir/pull" "$dir/oras.err" "$dir/attest.err" "$dir/manifest.json"
  jq -n --arg target "$t" --arg ref "$ref" --arg digest "$digest" --arg file "$file" --arg sha256 "${got#sha256:}" \
    '{target: $target, ref: $ref, digest: $digest, file: $file, sha256: $sha256}' >"$dir.json"
}

fetch() {
  local out="$1" raul="$2" allow="${3:-}" c v tag commit t failed=0 msg parts=()
  [ -z "$allow" ] || [ "$allow" = --allow-missing ] || { echo "unknown option $allow" >&2; return 2; }
  mkdir -p "$out/packages"
  for c in $COMPONENTS; do
    tag="$(scripts/component-version.sh "$c")"; v="${tag#v}"
    commit="$(git -C "components/$c" rev-parse HEAD)"
    local pk=()
    for t in $TARGETS; do
      if msg="$(check_package "$c" "$v" "$t" "$out/packages/$c/$t")"; then
        pk+=("$out/packages/$c/$t.json"); echo "ok   $c $v $t"
      elif [ -n "$allow" ]; then
        echo "::warning title=Component package missing::$msg"
      else
        echo "::error title=Component package missing::$msg"; failed=1
      fi
    done
    jq -n --arg name "$c" --arg version "$v" --arg commit "$commit" \
      --arg source "https://github.com/$OWNER/$c/tree/$tag" \
      '{name: $name, version: $version, commit: $commit, source: $source, linked: true, packages: [inputs]}' \
      ${pk[@]+"${pk[@]}"} </dev/null >"$out/packages/$c.json"
    parts+=("$out/packages/$c.json")
  done
  [ "$failed" = 0 ] || { echo "::error::A release needs the package of every Component for every platform; publish the missing ones from the Component's release workflow, then run this release again." >&2; return 1; }
  jq -n --arg raul "$raul" '{schema: "raul-parts/1", raul: $raul, parts: [inputs]}' "${parts[@]}" >"$out/PARTS.json"
  find "$out/packages" -name '*.json' -delete
}

self_test() {
  local d fake self; d="${SELFTEST_DIR:-$(mktemp -d)}"; trap 'rm -rf "$d"' RETURN
  self="$(cd "$(dirname "$0")" && pwd)/$(basename "$0")"
  fake="$d/bin"; mkdir -p "$fake" "$d/registry"
  # A fake registry: $d/registry/<component>/<tag>/{manifest.json,<file>}; one directory per tag, digests computed.
  cat >"$fake/oras" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
reg="$FAKE_REGISTRY"; sha() { if command -v sha256sum >/dev/null; then sha256sum "$1" | awk '{print $1}'; else shasum -a 256 "$1" | awk '{print $1}'; fi; }
by_ref() { local r="${1#*/*/}" c tag; c="${r%%[:@]*}"; tag="${r#*[:@]}"
  if [[ "$r" == *@sha256:* ]]; then for m in "$reg/$c"/*/manifest.json; do [ "sha256:$(sha "$m")" = "$tag" ] && { dirname "$m"; return; }; done; return 1; fi
  [ -f "$reg/$c/$tag/manifest.json" ] && echo "$reg/$c/$tag" || return 1; }
case "$1 $2" in
  "manifest fetch") d="$(by_ref "$3")" || { echo "not found" >&2; exit 1; }; cat "$d/manifest.json" ;;
  "resolve "*) d="$(by_ref "$2")"; if [ -f "$d/lie" ]; then cat "$d/lie"; else echo "sha256:$(sha "$d/manifest.json")"; fi ;;
  "pull "*) d="$(by_ref "$2")"; mkdir -p "$4"; for f in "$d"/*; do case "$(basename "$f")" in manifest.json|lie|unsigned) ;; *) cp "$f" "$4/" ;; esac; done ;;
  *) echo "fake oras: $*" >&2; exit 2 ;;
esac
EOF
  cat >"$fake/gh" <<'EOF'
#!/usr/bin/env bash
# gh attestation verify oci://<reg>/<c>@<digest> ...: fails when the package directory holds a file named "unsigned".
sha() { if command -v sha256sum >/dev/null; then sha256sum "$1" | awk '{print $1}'; else shasum -a 256 "$1" | awk '{print $1}'; fi; }
r="${3#oci://*/*/}"; c="${r%%@*}"; dg="${r#*@}"
for m in "$FAKE_REGISTRY/$c"/*/manifest.json; do [ "sha256:$(sha "$m")" = "$dg" ] && { [ -f "$(dirname "$m")/unsigned" ] && { echo "no attestations" >&2; exit 1; }; exit 0; }; done
exit 1
EOF
  chmod +x "$fake/oras" "$fake/gh"
  publish() { # publish COMPONENT VERSION TARGET [extra-layer]
    local p="$d/registry/$1/$2-$3" f="$1-$3.tar.gz"; mkdir -p "$p"; echo "$1 $2 $3" >"$p/$f"
    local layers; layers="$(jq -n --arg dg "sha256:$(sha256 "$p/$f")" --arg f "$f" '[{mediaType: "application/vnd.oci.image.layer.v1.tar", digest: $dg, size: 1, annotations: {"org.opencontainers.image.title": $f}}]')"
    [ -z "${4:-}" ] || layers="$(jq '. + .' <<<"$layers")"
    jq -n --argjson l "$layers" '{schemaVersion: 2, layers: $l}' >"$p/manifest.json"
  }
  # A fake checkout: components/<c>/.release-please-manifest.json and a git commit, run from $d/repo.
  mkdir -p "$d/repo/scripts"; cp "$(dirname "$self")/component-version.sh" "$d/repo/scripts/"
  for c in $COMPONENTS; do
    mkdir -p "$d/repo/components/$c"; echo '{".": "1.0.0"}' >"$d/repo/components/$c/.release-please-manifest.json"
    git -C "$d/repo/components/$c" init -q && git -C "$d/repo/components/$c" -c core.hooksPath=/dev/null -c commit.gpgsign=false -c user.name=t -c user.email=t@t commit -q --no-verify --allow-empty -m t
    for t in $TARGETS; do publish "$c" 1.0.0 "$t"; done
  done
  run() { (cd "$d/repo" && PATH="$fake:$PATH" FAKE_REGISTRY="$d/registry" COMPONENT_REGISTRY=ghcr.io/jorisjonkers-dev \
    bash ${SELFTEST_TRACE:+-x} "$self" fetch "$@") >"$d/log" 2>&1; }
  local fail=0 got
  expect() { # expect ok|fail DESCRIPTION ARGS...
    local want="$1" what="$2"; shift 2; rm -rf "$d/out"
    if run "$d/out" "$@"; then got=ok; else got=fail; fi
    if [ "$got" != "$want" ]; then echo "self-test: $what: expected $want, got $got" >&2; cat "$d/log" >&2; fail=1; fi
  }
  expect ok "every package present and signed is accepted" 2.0.0
  [ "$(jq '[.parts[].packages[]] | length' "$d/out/PARTS.json")" = 15 ] || { echo "self-test: PARTS.json does not list 15 packages" >&2; fail=1; }
  [ "$(jq -r '.parts[0].packages[0].ref' "$d/out/PARTS.json")" = "ghcr.io/jorisjonkers-dev/nv-rs:1.0.0-x86_64-unknown-linux-gnu" ] || { echo "self-test: wrong ref in PARTS.json" >&2; fail=1; }
  [ -f "$d/out/packages/ttwright-rs/universal-apple-darwin/ttwright-rs-universal-apple-darwin.tar.gz" ] || { echo "self-test: the fetched archive is not kept" >&2; fail=1; }
  rm -rf "$d/registry/loot-rs/1.0.0-x86_64-pc-windows-msvc"
  expect fail "a missing platform fails a release" 2.0.0
  expect ok "a missing platform is only a warning in a dry run" 2.0.0 --allow-missing
  grep -q "loot-rs:1.0.0-x86_64-pc-windows-msvc: not found" "$d/log" || { echo "self-test: the dry run does not name the missing package" >&2; fail=1; }
  publish loot-rs 1.0.0 x86_64-pc-windows-msvc
  echo tampered >>"$d/registry/nvmod-rs/1.0.0-universal-apple-darwin/nvmod-rs-universal-apple-darwin.tar.gz"
  expect fail "an archive that does not match its layer digest fails" 2.0.0
  publish nvmod-rs 1.0.0 universal-apple-darwin
  touch "$d/registry/lodwright-rs/1.0.0-x86_64-unknown-linux-gnu/unsigned"
  expect fail "a package without a provenance attestation fails" 2.0.0
  rm "$d/registry/lodwright-rs/1.0.0-x86_64-unknown-linux-gnu/unsigned"
  echo "sha256:$(printf '0%.0s' {1..64})" >"$d/registry/nv-rs/1.0.0-x86_64-pc-windows-msvc/lie"
  expect fail "a manifest that does not hash to the reported digest fails" 2.0.0
  rm "$d/registry/nv-rs/1.0.0-x86_64-pc-windows-msvc/lie"
  publish ttwright-rs 1.0.0 x86_64-unknown-linux-gnu two-layers
  expect fail "a package with more than one layer fails" 2.0.0
  publish ttwright-rs 1.0.0 x86_64-unknown-linux-gnu
  expect ok "the set passes again once repaired" 2.0.0
  [ "$fail" = 0 ] && echo "component-packages self-test ok"
  return "$fail"
}

case "${1:-}" in
  fetch) fetch "${2:?out folder}" "${3:?raul version}" "${4:-}" ;;
  --self-test) self_test ;;
  *) sed -n 2,19p "$0" >&2; exit 2 ;;
esac
