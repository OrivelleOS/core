#!/bin/sh
if [ -d /etc/skel/.config ] && [ ! -e "$HOME/.config/kdeglobals" ]; then
    mkdir -p "$HOME/.config"
    cp -a /etc/skel/.config/. "$HOME/.config/"
fi
