#!/usr/bin/env bash
# Runs the opt-in end-to-end test against a live Taiga instance.
set -euo pipefail

: "${TAIGA_E2E_URL:?set TAIGA_E2E_URL to the Taiga base URL}"
: "${TAIGA_E2E_USERNAME:?set TAIGA_E2E_USERNAME}"
: "${TAIGA_E2E_PASSWORD:?set TAIGA_E2E_PASSWORD}"

cargo test --test e2e -- --ignored --nocapture "$@"
