#!/usr/bin/env bash
set -euo pipefail

root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
out="$root/public/x86_64"
mkdir -p "$out"

for package_dir in "$root"/packages/*; do
  [[ -f "$package_dir/PKGBUILD" ]] || continue
  (cd "$package_dir" && makepkg --syncdeps --noconfirm --cleanbuild --clean)
  find "$package_dir" -maxdepth 1 -type f -name '*.pkg.tar.*' -exec cp -f {} "$out/" \;
done

repo-add "$out/orivelle.db.tar.gz" "$out"/*.pkg.tar.*
cp "$root/orivelle.conf" "$root/public/"

