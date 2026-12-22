# orivelleos CLI

Small developer tooling for OrivelleOS. The first command deploys an Arch
package to a test machine over SCP without embedding credentials or building a
shell command string.

```sh
orivelleos package update \
  --target user@orivelle-test \
  --artifact ./orivelle-compositor-0.1.0-1-x86_64.pkg.tar.zst \
  --install
```

The upload is performed by the system `scp` client and the optional install by
the system `ssh` client. SSH keys, host verification, and sudo policy remain
under the operator's control.

