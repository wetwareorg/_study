#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")"

bend version
bend PROOF.bend --verdict
bend PROOF.bend

reject_reuse() {
  local file=$1 binder=$2 output status=0
  output=$(bend "$file" --verdict 2>&1) || status=$?
  printf '%s\n' "$output"
  if [[ $status -ne 1 || $output != *"- observed : $binder (consumed more than once)"* ]]; then
    printf 'Expected an affine-use error in %s (got exit %s)\n' "$file" "$status" >&2
    return 1
  fi
  printf 'Rejected %s (exit %s)\n' "$file" "$status"
}

reject_reuse reuse_nonce.bend n
reject_reuse reuse_pad.bend p
reject_reuse reuse_cap.bend c

lean +leanprover/lean4:v4.35.0 -DwarningAsError=true Edge.lean
