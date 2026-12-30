#!/usr/bin/env bash
# Wrapper delegado al binario nativo en Rust (~/.local/bin/aspire-wall)
case "${1:-}" in
  "") exec "${HOME}/.local/bin/aspire-wall" next ;;
  "--current") exec "${HOME}/.local/bin/aspire-wall" current ;;
  "--dynamic") exec "${HOME}/.local/bin/aspire-wall" next ;;
  *) exec "${HOME}/.local/bin/aspire-wall" set "$1" ;;
esac
