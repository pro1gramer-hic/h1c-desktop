#!/bin/bash
set -u
ici=$(cd "$(dirname "$0")" && pwd)
cd "$ici" || exit 1
echecs=0
rate() { echo "ÉCHEC  $1"; echecs=$((echecs + 1)); }

gitleaks dir --redact --no-banner . >/dev/null 2>&1 || rate "gitleaks a trouvé un secret : lance « gitleaks dir --redact . »"

cles='-----BEGIN [A-Z ]*PRIVATE KEY|gh[pousr]_[A-Za-z0-9]{20,}|github_pat_|sk-[A-Za-z0-9_-]{20,}|AKIA[0-9A-Z]{16}|xox[abp]-|AIza[0-9A-Za-z_-]{30,}'
perso='[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+\.[a-z]{2,}|\.ts\.net|onrender\.com|azurecontainerapps\.io|azurecr\.io'
faux='secret@x\.fr|a@b\.fr|lea@a\.bj'
for motif in "$cles" "$perso"; do
    trouve=$(grep -rInoE --exclude-dir=.git --exclude=verifier.sh --exclude=Cargo.lock -- "$motif" . | grep -vE ":($faux)\$" || true)
    [ -z "$trouve" ] || rate "à relire : $(echo "$trouve" | cut -d: -f1,2 | tr '\n' ' ')"
done

moi=$(id -un)
comptes=(/mnt/c/Users/*/AppData/Local/h1c)
compte=$(basename "${comptes[0]%/AppData/Local/h1c}")
prenom=$(tr -d '\r\n' <"${comptes[0]}/prenom" 2>/dev/null || true)
for mot in "/home/$moi" "$compte" "$prenom"; do
    [ -n "$mot" ] && [ "$mot" != "*" ] || continue
    trouve=$(grep -rIlwF --exclude-dir=.git -- "$mot" . || true)
    [ -z "$trouve" ] || rate "nom personnel dans : $(echo "$trouve" | tr '\n' ' ')"
done

interdits=$(find . -path ./.git -prune -o -type f \( -name '*.env' -o -name '*.key' -o -name '*.pem' -o -name 'services.json' -o -name 'epingles' -o -name 'app.txt' -o -name '*.wav' -o -name '*.exe' \) -print)
[ -z "$interdits" ] || rate "fichiers à ne pas publier : $(echo "$interdits" | tr '\n' ' ')"

gros=$(find . -path ./.git -prune -o -type f -size +1M -print)
[ -z "$gros" ] || rate "fichiers de plus de 1 Mo : $(echo "$gros" | tr '\n' ' ')"

if [ "$echecs" -eq 0 ]; then echo "Rien à signaler."; fi
exit "$echecs"
