#!/bin/sh
set -eu

package_dir="$(dirname "$0")"
prefix="${PREFIX:-$HOME/.local}"
bin_dir="$prefix/bin"

install -d "$bin_dir"
install -m 755 "$package_dir/le" "$bin_dir/le"
install -m 644 "$package_dir/lexpand.lxp" "$bin_dir/lexpand.lxp"

if [ "$(uname -s)" = Darwin ] && xattr -p com.apple.quarantine "$bin_dir/le" >/dev/null 2>&1; then
    xattr -d com.apple.quarantine "$bin_dir/le"
fi

"$bin_dir/le" --version
printf 'Installed CLI and model in %s\n' "$bin_dir"
printf 'Add this directory to your PATH if needed.\n'
