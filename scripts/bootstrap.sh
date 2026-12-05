#!/usr/bin/env bash
# Check the host for the tools this port needs, and optionally install the user-level ones.
# It never uses sudo and never touches the phone.
set -euo pipefail

install=0
for arg in "$@"; do
	case "$arg" in
		--install) install=1 ;;
		-h|--help)
			sed -n '2,4p' "$0"
			echo "usage: $0 [--install]"
			exit 0
			;;
		*)
			echo "unknown argument: $arg" >&2
			exit 2
			;;
	esac
done

missing=()
need() {
	if ! command -v "$1" >/dev/null 2>&1; then
		missing+=("$1")
	fi
}

for tool in python3 adb fastboot dtc clang ld.lld lld-link llvm-objcopy qemu-system-aarch64 unzip; do
	need "$tool"
done

if ! command -v cargo >/dev/null 2>&1 && [ ! -x "$HOME/.cargo/bin/cargo" ]; then
	missing+=("cargo")
fi
if ! command -v gh >/dev/null 2>&1 && [ ! -x "$HOME/.local/bin/gh" ]; then
	missing+=("gh")
fi

if [ "${#missing[@]}" -eq 0 ]; then
	echo "all host tools found"
	exit 0
fi

echo "missing: ${missing[*]}"
if [ "$install" -eq 0 ]; then
	echo "run with --install to install rustup and a portable gh under your home (no sudo)"
	exit 1
fi

if [ ! -x "$HOME/.cargo/bin/cargo" ]; then
	echo "installing rustup (minimal profile)"
	curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs -o /tmp/opencode/rustup-init.sh
	sh /tmp/opencode/rustup-init.sh -y --profile minimal --default-toolchain stable
	"$HOME/.cargo/bin/rustup" component add rustfmt clippy
fi

if [ ! -x "$HOME/.local/bin/gh" ]; then
	echo "installing portable gh into $HOME/.local/opt"
	mkdir -p "$HOME/.local/opt" "$HOME/.local/bin"
	tag=$(curl -fsSL https://api.github.com/repos/cli/cli/releases/latest |
		sed -n 's/.*"tag_name": "\([^"]*\)".*/\1/p' | head -1)
	version=${tag#v}
	archive=/tmp/opencode/gh.tar.gz
	curl -fsSL "https://github.com/cli/cli/releases/download/${tag}/gh_${version}_linux_amd64.tar.gz" -o "$archive"
	tar -xzf "$archive" -C "$HOME/.local/opt"
	ln -sf "$HOME/.local/opt/gh_${version}_linux_amd64/bin/gh" "$HOME/.local/bin/gh"
fi

echo
echo "next:"
echo "  export PATH=\"\$HOME/.cargo/bin:\$HOME/.local/bin:\$PATH\""
echo "  gh auth login"
echo "  cargo run --manifest-path tools/caprip-debug/Cargo.toml -- doctor"
