import ctypes
import datetime
import os
import queue
import subprocess
import sys
import threading
import time

import mots
import tete
from bouche import Bouche
from mains import Interrompu, Mains, Refus, applis, curseur
from oreille import Decoupe, Micro, Oreille

MODELES = r"G:\h1c\voix\modeles"
VOIX = r"G:\ilot\voix-modeles\supertonic3"
REGLAGE = os.path.expandvars(r"%LOCALAPPDATA%\h1c\voix-ciel")
JOURS = "lundi mardi mercredi jeudi vendredi samedi dimanche".split()
MOIS = "janvier février mars avril mai juin juillet août septembre octobre novembre décembre".split()
ETAPES = 14
VERROU = threading.Lock()


def dire_a_la_barre(*morceaux):
    with VERROU:
        print("\t".join(" ".join(str(m).split()) for m in morceaux), flush=True)


def heure(t):
    return f"Il est {t.hour} heure{'s' * (t.hour > 1)}" + (f" {t.minute}." if t.minute else " pile.")


def date(t):
    return f"On est {JOURS[t.weekday()]} {'premier' if t.day == 1 else t.day} {MOIS[t.month - 1]}."


def batterie():
    e = (ctypes.c_ubyte * 12)()
    ctypes.windll.kernel32.GetSystemPowerStatus(e)
    return f"Il te reste {e[2]} pour cent de batterie" + (", et tu es branché." if e[0] == 1 else ".")


def rappeler(phrase):
    p = ["wsl.exe", "--cd", "~", "-e", ".local/bin/h1c-pages", "rappel"]
    s = subprocess.run(p, input=phrase.encode(), capture_output=True, creationflags=0x08000000)
    return s.stdout.decode("utf-8", "replace").strip() or "Je n'arrive pas à noter ce rappel."


def carnet():
    s = subprocess.run(["wsl.exe", "--cd", "~", "-e", ".local/bin/h1c-ciel"], capture_output=True, creationflags=0x08000000)
    l = [x.split("\t")[1:3] for x in s.stdout.decode("utf-8", "replace").splitlines() if x.startswith("date\t")]
    return " ".join(f"{q} : {c}." for q, c in l[:3]) or "Tu n'as rien de prévu."


class Ciel:
    def __init__(self):
        self.bouche = Bouche(VOIX, lambda n: dire_a_la_barre("niveau", f"{n:.3f}"))
        self.bouche.voix = self.voix_gardee()
        self.mains = Mains()
        self.tete = tete.Tete()
        self.micro = Micro()
        self.applis = {}
        self.ecoute = False
        self.libre = 0.0
        self.reponse = None
        self.travail = None
        self.annonce = None
        self.annule = threading.Event()
        self.bouge = False
        self.image = None
        threading.Thread(target=self.lire_applis, daemon=True).start()

    def lire_applis(self):
        self.applis = applis()

    @staticmethod
    def voix_gardee():
        try:
            with open(REGLAGE, encoding="utf-8") as f:
                return "yandere" if f.read().strip() == "yandere" else "normale"
        except OSError:
            return "normale"

    def etat(self, e=None):
        repos = "coupe" if self.micro.flux is None else ("ecoute" if time.monotonic() < self.libre else "veille")
        dire_a_la_barre("etat", e or repos)

    def annoncer(self, phrase):
        self.finir_annonce()
        self.annonce = threading.Thread(target=self.dire, args=(phrase,), daemon=True)
        self.annonce.start()

    def finir_annonce(self):
        a, self.annonce = self.annonce, None
        if a:
            a.join()

    def dire(self, texte, langue="fr", ecrit=None):
        texte = tete.pour_la_voix(texte)
        if not texte or self.annule.is_set():
            return
        dire_a_la_barre("reponse", ecrit or texte)
        self.etat("parle")
        try:
            self.bouche.dire(texte, langue)
        except Exception:
            dire_a_la_barre("souci", "Je n'arrive pas à faire sortir le son.")

    def attendre_accord(self, quoi):
        self.finir_annonce()
        self.reponse = queue.Queue()
        dire_a_la_barre("question", quoi)
        self.dire(f"{quoi} Je continue ?", ecrit=quoi)
        self.libre = time.monotonic() + 15
        self.etat("question")
        try:
            return self.reponse.get(timeout=15)
        except queue.Empty:
            return False
        finally:
            self.reponse = None
            self.libre = 0.0
            dire_a_la_barre("question", "")

    def sur_place(self, quoi, v):
        t = datetime.datetime.now()
        if quoi in ("volume", "musique", "mode"):
            dire_a_la_barre("faire", quoi, v)
            if quoi in ("volume", "mode"):
                self.dire("Voilà.")
        elif quoi == "bureau":
            self.mains.bureau(v)
        elif quoi == "ouvrir":
            nom = mots.trouver(v, self.applis)
            if nom is None:
                return False
            subprocess.Popen(["explorer.exe", f"shell:AppsFolder\\{self.applis[nom]}"])
            self.dire(f"J'ouvre {nom}.")
        elif quoi == "rappel":
            self.dire(rappeler(v))
        elif quoi == "voix":
            self.changer_voix(v)
            nom = tete.prenom()
            toi = f"toi, {nom}" if nom else "toi"
            self.dire(f"Je serai toujours là pour {toi}. Rien que pour toi." if v == "yandere" else "Voilà, je suis redevenue moi.")
        elif quoi == "salut":
            if v == "nuit":
                self.dire("おやすみなさい、ご主人様。", "ja", "Bonne nuit, maître.")
            else:
                self.dire("お帰りなさいませ、ご主人様。", "ja", "Bienvenue chez toi, maître.")
        else:
            self.dire({"heure": lambda: heure(t), "date": lambda: date(t), "batterie": batterie, "carnet": carnet}[quoi]())
        return True

    def changer_voix(self, v):
        self.bouche.voix = "yandere" if v == "yandere" else "normale"
        os.makedirs(os.path.dirname(REGLAGE), exist_ok=True)
        with open(REGLAGE, "w", encoding="utf-8") as f:
            f.write(self.bouche.voix)
        dire_a_la_barre("voix", self.bouche.voix)

    def agir(self, quoi, v):
        m = self.mains
        nom = m.nom(v) if quoi == "cliquer" else v
        if tete.grave(quoi, nom):
            phrase = {"entree": "Je vais valider avec Entrée.", "suppr": "Je vais supprimer."}
            demande = phrase.get(nom, f"Je vais cliquer sur « {nom[:60]} ».")
            if not self.attendre_accord(demande):
                raise Refus("D'accord, je ne le fais pas.")
            m.pose = curseur()
            self.etat("agit")
        if quoi == "ouvrir":
            trouve = mots.trouver(v, self.applis)
            if trouve is None:
                return f"{v} n'est pas installé."
            m.ouvrir(self.applis[trouve])
        elif quoi in ("volume", "musique"):
            dire_a_la_barre("faire", quoi, v)
        elif quoi == "regarder":
            return m.regarder()
        elif quoi == "voir":
            self.image = m.voir()
            return "La photo de l'écran est jointe."
        elif quoi == "internet":
            return "Trouvé sur le web : " + self.tete.internet(v)
        elif quoi == "fichiers":
            return m.fichiers(v)
        else:
            getattr(m, quoi)(v)
        return f"{quoi} {nom[:80]} : fait."

    def reflechir(self, demande):
        t = datetime.datetime.now()
        texte = f"({date(t)} {heure(t)})\n{demande}"
        self.mains.commencer()
        self.image = None
        for _ in range(ETAPES):
            self.etat("agit" if self.bouge else "pense")
            image, self.image = self.image, None
            r = self.tete.demander(texte, image)
            if self.annule.is_set():
                return
            if r is None:
                return self.dire("Je n'arrive pas à joindre Claude. Vérifie Internet ou ta connexion à Claude.")
            phrase, actions = r
            if not actions:
                self.finir_annonce()
                self.dire(phrase)
                if phrase.endswith("?"):
                    self.libre = time.monotonic() + 9
                return
            if not self.bouge and any(q in tete.GESTES for q, _ in actions):
                self.bouge = True
                self.mains.pose = curseur()
                dire_a_la_barre("geste", "1")
            self.annoncer(phrase)
            suite = [self.agir(q, v) for q, v in actions]
            texte = "<resultat>\n" + "\n".join(suite) + f"\n</resultat>\nDemande de l’utilisateur : {demande}"
        self.dire("Je n'y arrive pas en si peu d'étapes, je préfère m'arrêter là.")

    def traiter(self, demande):
        try:
            o = mots.ordre(demande)
            if not (o and self.sur_place(*o)):
                self.reflechir(demande)
        except Interrompu:
            self.bouche.taire()
            self.finir_annonce()
            if not self.annule.is_set():
                self.dire("Tu as repris la souris, je te laisse faire.")
        except Refus as e:
            self.finir_annonce()
            self.dire(str(e))
        except Exception as e:
            dire_a_la_barre("souci", f"{type(e).__name__} : {e}")
            self.dire("Je me suis emmêlée, désolée.")
        finally:
            if self.bouge:
                dire_a_la_barre("geste", "0")
            self.bouge = False
            self.micro.vider()
            self.travail = None
            self.etat()

    def arreter(self):
        self.annule.set()
        self.mains.arret = True
        self.bouche.taire()
        self.tete.arreter()
        if self.reponse:
            self.reponse.put(False)
        if self.travail:
            self.travail.join(3)

    def recevoir(self, demande):
        dire_a_la_barre("mot", demande)
        if self.reponse:
            a = mots.accord(demande)
            if a is not None:
                self.reponse.put(a)
            return
        o = mots.ordre(demande)
        if o in (("stop", ""), ("couper", "")):
            self.arreter()
            self.libre = 0.0
            if o[0] == "couper":
                self.ecoute = False
                self.micro.fermer()
            return self.etat()
        if self.travail:
            self.arreter()
        self.annule.clear()
        self.libre = 0.0
        self.travail = threading.Thread(target=self.traiter, args=(demande,), daemon=True)
        self.travail.start()

    def parler_seule(self, *mots):
        def suite():
            self.dire(*mots)
            self.travail = None
            self.etat()

        avant = self.travail
        if avant:
            avant.join(12)
        self.annule.clear()
        self.travail = threading.Thread(target=suite, daemon=True)
        self.travail.start()

    def appelee(self, texte, fini):
        oui = mots.peut_etre(texte, fini)
        if oui and mots.APPEL.match(texte):
            self.etat("ecoute")
        return oui

    def entendue(self, texte, garde):
        texte = mots.choisir(texte, garde) if garde else texte
        self.etat()
        suite = mots.reveil(texte)
        if suite is None and time.monotonic() < self.libre and len(texte.split()) > 0:
            suite = mots.net(texte)
        if suite is None:
            return
        if suite:
            return self.recevoir(suite)
        self.libre = time.monotonic() + 8
        self.annule.clear()
        self.dire("Oui ?")
        self.micro.vider()
        self.libre = time.monotonic() + 8
        self.etat()

    def consigne(self, ligne):
        quoi, _, v = ligne.strip().partition(" ")
        if quoi == "ecouter":
            self.ecoute = True
        elif quoi == "couper":
            self.ecoute = False
            self.libre = 0.0
            self.micro.fermer()
        elif quoi == "parler":
            if self.travail:
                self.arreter()
            self.libre = time.monotonic() + 9
        elif quoi == "stop":
            self.arreter()
            self.libre = 0.0
        elif quoi == "voix":
            self.changer_voix(v)
        elif quoi in ("oui", "non") and self.reponse:
            self.reponse.put(quoi == "oui")
        elif quoi == "dis":
            self.parler_seule(v)
            return True
        elif quoi == "texte":
            return self.recevoir(v)
        elif quoi == "quitter":
            return False
        self.etat()
        return True

    def rebrancher(self):
        if self.travail or self.bouche.occupee():
            self.micro.fermer()
        else:
            self.micro.renouer()

    def tourner(self):
        ordres = queue.Queue()

        def lire():
            for l in sys.stdin:
                ordres.put(l)
            ordres.put("quitter")

        threading.Thread(target=lire, daemon=True).start()
        oreille = Oreille(MODELES)
        coupe = Decoupe(oreille, self.appelee, self.entendue)
        dire_a_la_barre("voix", self.bouche.voix)
        self.etat()
        etait_libre = False
        while True:
            while not ordres.empty():
                if self.consigne(ordres.get()) is False:
                    self.arreter()
                    return
            libre = time.monotonic() < self.libre
            if etait_libre and not libre and not self.travail:
                self.etat()
            etait_libre = libre
            if not (self.ecoute or libre):
                if self.micro.flux and not self.travail:
                    self.micro.fermer()
                    self.etat()
                time.sleep(0.05)
                continue
            try:
                if self.micro.flux is None:
                    self.micro.ouvrir()
                    self.etat()
                pas = self.micro.file.get(timeout=1.0)
            except queue.Empty:
                self.rebrancher()
                continue
            except Exception:
                dire_a_la_barre("souci", "Je ne trouve pas de micro.")
                self.rebrancher()
                time.sleep(3)
                continue
            if self.micro.mort():
                self.rebrancher()
                continue
            if self.bouche.occupee():
                coupe.vider()
                continue
            coupe.ajouter(pas, libre)


if __name__ == "__main__":
    sys.stdin.reconfigure(encoding="utf-8")
    sys.stdout.reconfigure(encoding="utf-8")
    Ciel().tourner()
