# h1c-desktop

Mon bureau Windows sur mesure : une barre en haut, un dock, neuf bureaux,
l’assistante vocale Ciel, un écran de verrouillage et la commande `h1c`
pour piloter le PC depuis le terminal WSL.

Ce dépôt ne contient que du code et des réglages. Il ne contient aucune clé,
aucun mot de passe et aucun fichier personnel.

## Ce qu’il y a dedans

| Dossier | Contenu | Installé dans |
|---|---|---|
| `windows/barre` | La barre, le dock, Ciel à l’écran, le verrouillage (Rust) | `%LOCALAPPDATA%\h1c\h1c-barre.exe` |
| `windows/bureaux` | Les neuf bureaux et les gestes du pavé tactile (Rust) | `%LOCALAPPDATA%\h1c\h1c-bureaux.exe` |
| `windows/voix` | L’écoute et la voix de Ciel (Python) | `%LOCALAPPDATA%\h1c\voix` |
| `windows/themes` | Thèmes Firefox, Discord et Spotify | à copier à la main |
| `wsl/.local/bin` | `h1c`, `h1c-ciel`, `h1c-pages`, `h1c-mission`, `h1c-docteur`, `h1c-tete`, `atelier` | `~/.local/bin` |
| `wsl/.local/share/h1c/essais` | Les tests des commandes WSL | `~/.local/share/h1c/essais` |
| `wsl/.config` | Réglages de l’atelier (tmux) et du terminal | `~/.config` |

## Ce qui n’y est pas, exprès

- Les clés et mots de passe. Le code les lit au moment de s’en servir, dans
  `~/.config/space`, `~/.config/gmail` et la session `gh`.
- `~/.config/h1c/services.json`, la liste de mes sites à surveiller.
  `wsl/.config/h1c/services.exemple.json` montre sa forme.
- Le code de l’écran de verrouillage. Il est gardé haché dans `%LOCALAPPDATA%\h1c`.
- Les modèles de voix, les sons, les programmes compilés et l’environnement Python.

## Réglages personnels

Ils restent sur le PC, dans `%LOCALAPPDATA%\h1c`, et ne sont jamais copiés ici.

- `prenom` : le prénom que Ciel et l’écran d’accueil utilisent. Sans ce fichier, ils saluent sans nom.
- `epingles` : les applications du dock, une par ligne : nom, cible et programmes, séparés par des tabulations.
  Sans ce fichier, le dock prend la liste de départ écrite dans `windows/barre/src/rangee.rs`.

Les commandes WSL trouvent seules le profil Windows où h1c est installé.
La variable `H1C_UTILISATEUR` permet d’en imposer un autre.

## Construire

Sous Windows, dans `windows/barre` puis `windows/bureaux` :

```
cargo test --lib
cargo build --release
```

## Tester les commandes WSL

```
python3 -m pytest wsl/.local/share/h1c/essais
```

## Mettre le dépôt à jour

```
./ramasser.sh    # recopie le code installé sur le PC
./verifier.sh    # cherche les clés, les adresses et les gros fichiers
```

`verifier.sh` doit répondre « Rien à signaler. » avant chaque enregistrement.

## Sources et licences

- L’allure (barre haute, dock caché, équerres, couleurs tirées de la pochette) s’inspire de
  [rice-cockpit](https://github.com/Salemgnk/rice-cockpit), sans en reprendre le code.
- Les carrés de Ciel adaptent du code de [Coucou](https://github.com/Louis-CFM/coucou), sous licence MIT :
  voir `windows/barre/LICENCE-COUCOU.txt`.
- Les polices JetBrains Mono, Onest et Fraunces sont sous licence SIL Open Font License :
  voir `windows/barre/polices/LICENCES.txt`.
