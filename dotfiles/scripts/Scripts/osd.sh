#!/usr/bin/env bash
# Wrapper delegado al binario nativo en Rust (~/.local/bin/aspire-osd)
exec "${HOME}/.local/bin/aspire-osd" "$@"
