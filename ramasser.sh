#!/bin/bash
set -eu
ici=$(cd "$(dirname "$0")" && pwd)
sources=(/mnt/c/Users/*/dev/h1c)
w=${sources[0]}
[ -d "$w" ] || { echo "Dossier dev/h1c introuvable sous Windows."; exit 1; }
sans=(--exclude target --exclude env --exclude __pycache__ --exclude .pytest_cache)

for d in barre bureaux voix themes; do
    mkdir -p "$ici/windows/$d"
    rsync -a --delete "${sans[@]}" "$w/$d/" "$ici/windows/$d/"
done

mkdir -p "$ici/wsl/.local/bin" "$ici/wsl/.local/share/h1c/essais" "$ici/wsl/.config/atelier" "$ici/wsl/.config/h1c"
for f in h1c h1c-ciel h1c-docteur h1c-mission h1c-pages h1c-tete atelier atelier-salon; do
    cp -p "$HOME/.local/bin/$f" "$ici/wsl/.local/bin/$f"
done
rsync -a --delete "${sans[@]}" --include '*.py' --exclude '*' "$HOME/.local/share/h1c/essais/" "$ici/wsl/.local/share/h1c/essais/"
cp -p "$HOME/.config/atelier/tmux.conf" "$ici/wsl/.config/atelier/tmux.conf"
cp -p "$HOME/.config/h1c/mission.zsh" "$ici/wsl/.config/h1c/mission.zsh"
echo "Copie faite. Lance ./verifier.sh avant d’enregistrer."
