# OrivelleOS/core

Core packages and repository tooling for OrivelleOS.

This repository is designed to publish an ordinary pacman repository through
GitHub Pages. The live ISO and installed systems consume packages from this
repository; the installer does not copy the live root filesystem to disk.

## Repository endpoint

After Pages is enabled, the package repository will be available at:

```text
https://orivelleos.github.io/core/
```

The generated `orivelle.conf` can be copied into `/etc/pacman.conf.d/`.

The repository also builds the Calamares installer package from its current
Arch packaging recipe. Calamares is used only as the installer frontend; its
package and configuration modules install the Orivelle package set and write
the target system configuration.

## Build locally

```sh
./scripts/build-repo.sh
```

The script builds every package directory with `makepkg`, creates the pacman
database with `repo-add`, and writes the static repository to `public/`.

