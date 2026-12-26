zmodload zsh/datetime
autoload -Uz add-zsh-hook
typeset -g _h1c_etat=$HOME/.local/state/h1c/cible _h1c_ligne= _h1c_commande= _h1c_debut= _h1c_journal= _h1c_dossier=

_h1c_cible() {
  emulate -L zsh
  local ligne=
  [[ -r $_h1c_etat ]] && IFS= read -r ligne <$_h1c_etat
  [[ $ligne == $_h1c_ligne ]] && return
  _h1c_ligne=$ligne
  if [[ -z $ligne ]]; then
    unset CIBLE MISSION
    return
  fi
  local champs=("${(@ps:\t:)ligne}")
  export CIBLE=$champs[1] MISSION=$champs[3]
}

_h1c_avant() {
  emulate -L zsh
  _h1c_cible
  _h1c_commande=
  [[ -n $_h1c_ligne && ${H1C_JOURNAL:-oui} != non && -n $1 && $1 != [[:space:]]* ]] || return
  _h1c_commande=$1 _h1c_debut=$EPOCHREALTIME _h1c_journal=$MISSION/journal.tsv _h1c_dossier=$PWD
}

_h1c_apres() {
  local code=$?
  emulate -L zsh
  if [[ -n $_h1c_commande && -d ${_h1c_journal:h} ]]; then
    local quand c=${_h1c_commande//\\/\\\\}
    c=${${c//$'\n'/\\n}//$'\t'/\\t}
    strftime -s quand '%F %T' ${_h1c_debut%.*}
    print -r -- "$quand"$'\t'"$code"$'\t'"$(( ${EPOCHREALTIME%.*} - ${_h1c_debut%.*} ))"$'\t'"${_h1c_dossier//[[:cntrl:]]/ }"$'\t'"$c" >>$_h1c_journal
  fi
  _h1c_commande=
  _h1c_cible
}

add-zsh-hook preexec _h1c_avant
add-zsh-hook precmd _h1c_apres
_h1c_cible
