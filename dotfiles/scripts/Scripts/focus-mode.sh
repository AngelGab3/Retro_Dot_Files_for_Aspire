#!/usr/bin/env bash
# Wrapper delegado al binario nativo en Rust (~/.local/bin/aspire-pomo)
exec "${HOME}/.local/bin/aspire-pomo" focus-toggle
