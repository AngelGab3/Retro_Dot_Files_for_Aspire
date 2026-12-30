#!/usr/bin/env bash
# ---------------------------------------------------------------------------
# quick-note.sh — Nota rápida flotante en Markdown (Super + N)
# ---------------------------------------------------------------------------
set -euo pipefail

NOTES_DIR="${HOME}/Notes"
NOTE_FILE="${NOTES_DIR}/quick-notes.md"
TODAY="$(date +%Y-%m-%d)"
NOW="$(date +%H:%M)"

mkdir -p "${NOTES_DIR}"
if [[ ! -f "${NOTE_FILE}" ]]; then
  printf '# Quick Notes — Aspire\n' > "${NOTE_FILE}"
fi

if ! grep -q "^## ${TODAY}" "${NOTE_FILE}"; then
  printf '\n## %s (%s)\n\n- \n' "${TODAY}" "${NOW}" >> "${NOTE_FILE}"
fi

exec foot --app-id=aspire-float --title="Quick Note" -e nvim + "${NOTE_FILE}"
