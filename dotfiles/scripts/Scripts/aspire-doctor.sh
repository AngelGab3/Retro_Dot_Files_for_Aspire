#!/usr/bin/env bash
# Wrapper delegado al binario nativo en Rust (~/.local/bin/aspire-doctor)
exec "${HOME}/.local/bin/aspire-doctor" "$@"
