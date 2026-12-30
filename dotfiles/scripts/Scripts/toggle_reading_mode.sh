#!/usr/bin/env bash
# Wrapper delegado al binario nativo en Rust (~/.local/bin/aspire-osd)
if [[ "${1:-}" == "status" ]]; then
  exec "${HOME}/.local/bin/aspire-osd" reading-status
fi
exec "${HOME}/.local/bin/aspire-osd" reading-toggle
