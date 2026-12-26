import difflib
import re
import unicodedata

NOM = r"(?:ciels?|cielle|siel+e?|sciel)"
APPEL = re.compile(rf"^\W*(?:(?:hey|hé|eh|ok|okay|dis|salut|coucou|bonjour|bonsoir)\W+)?(?:et\W+)?{NOM}\b\W*", re.I)

CONFUSION = re.compile(r"^\W*(?:(?:hey|hé|ok|dis)\W+)?(?:si|c'est|ses|ces|sa|s'y) elles?\b\W*", re.I)
ADRESSE = re.compile(
    r"(?:tu |peux[- ]tu|pourrais[- ]tu|est[- ]ce|pourquoi|comment|c'est quoi|qu'est|quel|combien|où |qui est|\w+[- ]moi\b"
    r"|aide|traduis|résume|cherche|clique|écris|raconte|regarde l'écran|descends|remonte la page)",
    re.I,
)

CHIFFRES = {
    m: n
    for n, m in enumerate(
        "zéro un deux trois quatre cinq six sept huit neuf dix onze douze treize quatorze quinze seize".split()
    )
}
CHIFFRES |= {"vingt": 20, "trente": 30, "quarante": 40, "cinquante": 50, "soixante": 60}
CHIFFRES |= {"soixante-dix": 70, "quatre-vingts": 80, "quatre-vingt": 80, "quatre-vingt-dix": 90, "cent": 100}

SON = r"(?:le |la |du )?(?:son|sang|volume)"
MUSIQUE = r"(?:la |le |cette |une )?(?:musique|chanson|morceau|titre|piste)"
UN_PEU = r"(?: un peu| encore)?"

MODES = {"ctf": "ctf", "ia": "ia", "intelligence artificielle": "ia", "code": "code", "jeu": "jeu",
         "jeux": "jeu", "gaming": "jeu", "focus": "focus", "concentration": "focus", "nuit": "nuit",
         "combat": "combat"}

REGLES = [
    (r"(?:stop|arrête|arrête[- ]toi|tais[- ]toi|chut|silence|laisse tomber|annule)", ("stop", "")),
    (r"(?:arrête de (?:m'|nous )?écouter|n'écoute plus|coupe (?:le|ton) micro|dors)", ("couper", "")),
    (rf"(?:monte|montre|augmente|plus fort){UN_PEU}(?: {SON})?{UN_PEU}", ("volume", "+10")),
    (rf"(?:baisse|diminue|moins fort){UN_PEU}(?: {SON})?{UN_PEU}", ("volume", "-10")),
    (rf"(?:coupe|enlève) {SON}", ("volume", "0")),
    (rf"(?:mets?|met|règle) {SON} à (?P<n>[\w-]+)(?: ?%| pour ?cent)?", ("volume", None)),
    (rf"(?:mets? (?:en |sur )?|met )?pause(?: {MUSIQUE})?|(?:arrête|coupe) {MUSIQUE}", ("musique", "pause")),
    (rf"(?:lecture|(?:remets?|relance|reprends|joue|lance) {MUSIQUE})", ("musique", "lecture")),
    (rf"(?:(?:mets? |mais |passe (?:à )?)?{MUSIQUE} )?(?:suivante?|d'après)", ("musique", "suivante")),
    (rf"(?:(?:mets? |reviens à )?{MUSIQUE} )?(?:précédente?|d'avant)", ("musique", "precedente")),
    (r"(?:va |passe |ouvre |aller )?(?:au |sur le |le |à )?bureau (?:numéro )?(?P<n>\w+)", ("bureau", None)),
    (r"(?:il est )?quelle heure(?: est[- ]il| il est)?|il est quelle heure|donne(?:-| )moi l'heure", ("heure", "")),
    (r"(?:on est |c'est |nous sommes )?quel(?:le)? (?:jour|date)(?: .*)?", ("date", "")),
    (r"(?:il (?:me )?reste )?combien (?:de|il reste de) batterie|(?:la |ma )?batterie", ("batterie", "")),
    (r"(?:passe en |mets? (?:toi en )?(?:le )?|active (?:le )?)?(?:mode |voix )yand[eé]r[eé]", ("voix", "yandere")),
    (r"(?:reprends |mets? |remets )?(?:ta |la |une |en )?(?:mode |voix )normale?", ("voix", "normale")),
    (r"(?:reviens (?:en )?|remets? tout comme avant|quitte le mode|arrête le mode|fin du mode)(?:mode normal| \w+)?", ("mode", "normal")),
    (r"bonne nuit|au revoir|à demain|je vais (?:dormir|me coucher)", ("salut", "nuit")),
    (r"je suis (?:rentrée?|de retour|revenue?)", ("salut", "retour")),
    (r"(?P<n>(?:tu peux )?(?:me )?rappelle[rs]?(?:[- ]moi)? .+)", ("rappel", None)),
    (r"(?:c'est quoi |quelles sont )?mes (?:prochaines )?échéances|qu'est-ce que j'ai de prévu", ("carnet", "")),
]
REGLES = [(re.compile(r, re.I), o) for r, o in REGLES]
OUVRIR = re.compile(
    r"(?:ouvre|lance|démarre|mets|va sur)(?:[- ]moi)? (?:l'application |l'appli |le logiciel |l'|la |le |les )?(?P<a>.+)", re.I
)
MODE = re.compile(
    r"(?:passe en |mets?(?:[- ]toi)? (?:en |le )?|active (?:le )?|lance (?:le )?)?mode (?P<m>c\.?t\.?f\.?|i\.?a\.?|intelligence artificielle|\w+)"
    r"(?: (?P<suite>.{1,60}))?",
    re.I,
)
PLUSIEURS = re.compile(r"\b(?:et|puis|pour|avec|dans|sur|qui|ensuite)\b", re.I)
SURNOMS = {
    "vs code": "visual studio code",
    "vscode": "visual studio code",
    "explorateur": "explorateur de fichiers",
    "fichiers": "explorateur de fichiers",
    "mes fichiers": "explorateur de fichiers",
    "navigateur": "firefox",
    "notes": "my_notion",
}


def net(t):
    return re.sub(r"\s+", " ", t.replace("’", "'")).strip(" \t\n.!,;…")


def plat(t):
    t = unicodedata.normalize("NFD", net(t).lower())
    return "".join(c for c in t if unicodedata.category(c) != "Mn")


def reveil(texte):
    m = APPEL.match(texte)
    if m:
        return net(texte[m.end() :])
    m = CONFUSION.match(texte)
    if not m:
        return None
    suite = net(texte[m.end() :])
    o = ordre(suite)
    certain = o and (o[0] != "ouvrir" or len(o[1].split()) <= 2 and "," not in o[1])
    return suite if not suite or certain or ADRESSE.match(suite) else None


def peut_etre(texte, fini=False):
    return bool(APPEL.match(texte) or CONFUSION.match(texte)) or fini and plat(texte) in ("si", "s'il", "cie", "sie")


def choisir(texte, garde):
    if reveil(texte) is not None:
        return texte
    if reveil(garde):
        return garde
    return texte or ("Ciel" if peut_etre(garde, True) else "")


def nombre(mot):
    if mot.isdigit():
        return int(mot)
    return CHIFFRES.get(mot.lower())


def ordre(texte):
    t = net(texte).rstrip(" ?")
    t = re.sub(r"(?:,? (?:s'il te plaît|s'il te plait|stp|merci))$", "", t, flags=re.I)
    for regle, (quoi, valeur) in REGLES:
        m = regle.fullmatch(t)
        if not m:
            continue
        if valeur is not None:
            return quoi, valeur
        if quoi == "rappel":
            return quoi, m["n"]
        n = nombre(m["n"])
        if n is not None and n <= (9 if quoi == "bureau" else 100):
            return quoi, str(n)
    m = MODE.fullmatch(t)
    if m:
        nom = plat(m["m"]).replace(".", "")
        if nom in MODES:
            return "mode", " ".join([MODES[nom], *(net(m["suite"] or "").split())])
    m = OUVRIR.fullmatch(t)
    if m and not PLUSIEURS.search(m["a"]):
        return "ouvrir", m["a"].lower()
    return None


def accord(texte):
    t = plat(texte)
    if re.search(r"\b(non|annule|laisse|stop|arrete|surtout pas|pas)\b", t):
        return False
    if re.search(r"\b(oui|ouais|vas[- ]y|d'accord|ok|okay|confirme|c'est bon)\b", t):
        return True
    return None


def trouver(nom, applis):
    n = plat(nom)
    n = plat(SURNOMS.get(n, n))
    noms = {plat(a): a for a in applis}
    if n in noms:
        return noms[n]
    dedans = sorted((k for k in noms if re.search(rf"\b{re.escape(n)}\b", k)), key=len)
    if dedans:
        return noms[dedans[0]]
    colles = {k.replace(" ", ""): a for k, a in noms.items()}
    proche = difflib.get_close_matches(n.replace(" ", ""), colles, 1, 0.7)
    if not proche or abs(len(proche[0]) - len(n.replace(" ", ""))) > 2:
        return None
    return colles[proche[0]]
