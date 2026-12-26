import json
import os
import tempfile
import threading
import unittest
from unittest import mock

import numpy as np

import bouche
import mains
import mots
import oreille
import tete


class Reveil(unittest.TestCase):
    def test_son_nom(self):
        for t, r in [
            ("Ciel, ouvre Firefox.", "ouvre Firefox"),
            ("Ciel.", ""),
            ("Hey Ciel, quelle heure est-il ?", "quelle heure est-il ?"),
            ("Dis Ciel mets pause", "mets pause"),
            ("Siel, monte le son", "monte le son"),
            ("OK Ciel ! Stop.", "Stop"),
            ("Et ciel.", ""),
            ("Ok et ciel ouvre Spotify", "ouvre Spotify"),
        ]:
            self.assertEqual(mots.reveil(t), r, t)

    def test_si_elle(self):
        for t, r in [
            ("Si elle monte le son.", "monte le son"),
            ("Si elle ouvre Firefox.", "ouvre Firefox"),
            ("Si elle va au bureau 3.", "va au bureau 3"),
            ("Si elle, explique-moi la mer.", "explique-moi la mer"),
            ("Si elle tu peux chercher un film ?", "tu peux chercher un film ?"),
            ("Si elle.", ""),
        ]:
            self.assertEqual(mots.reveil(t), r, t)
        for t in ["Si elle ouvre la porte, je sors.", "Si elle me dit oui", "Si elle veut", "Si elle monte dans le bus"]:
            self.assertIsNone(mots.reveil(t), t)

    def test_debut_de_phrase(self):
        self.assertTrue(mots.peut_etre("Si elle expli"))
        self.assertFalse(mots.peut_etre("On va manger"))
        self.assertTrue(mots.peut_etre("Si", True))
        self.assertFalse(mots.peut_etre("Si"))

    def test_deux_oreilles(self):
        self.assertEqual(mots.choisir("Ciel, ouvre Word.", "Si elle ouvre mots"), "Ciel, ouvre Word.")
        self.assertEqual(mots.choisir("", "Si"), "Ciel")
        self.assertEqual(mots.choisir("Merci à l'ouvre Firefox", "Si elle ouvre Firefox"), "Si elle ouvre Firefox")
        self.assertEqual(mots.choisir("Il va pleuvoir", "Si elle veut"), "Il va pleuvoir")

    def test_pas_son_nom(self):
        for t in ["Le ciel est bleu.", "Regarde le ciel", "Si elle vient, dis-le.", "", "Logiciel", "Officiel, ouvre"]:
            self.assertIsNone(mots.reveil(t), t)


class Panne(unittest.TestCase):
    def test_reecoute_apres_un_son_rate(self):
        b = bouche.Bouche.__new__(bouche.Bouche)
        b.niveau, b.silence, b.joue, b.jusqu_a = lambda n: None, threading.Event(), False, 0.0
        with mock.patch.object(bouche.sd, "OutputStream", side_effect=OSError):
            self.assertRaises(OSError, b.jouer, np.zeros(10, "float32"))
        self.assertFalse(b.joue)

    def test_micro_mort(self):
        m = oreille.Micro()
        vide, bruit = np.zeros((512, 1), "float32"), np.full((512, 1), 1e-5, "float32")
        for _ in range(oreille.MORT):
            m.recevoir(vide, 512, None, None)
        self.assertTrue(m.mort())
        m.recevoir(bruit, 512, None, None)
        self.assertFalse(m.mort())


class Ordres(unittest.TestCase):
    def test_sur_place(self):
        for t, r in [
            ("ouvre Firefox", ("ouvrir", "firefox")),
            ("Lance moi l'application Discord.", ("ouvrir", "discord")),
            ("monte le son", ("volume", "+10")),
            ("montre le son", ("volume", "+10")),
            ("baisse un peu le volume", ("volume", "-10")),
            ("mets le son à 30 %", ("volume", "30")),
            ("mets le volume à trente", ("volume", "30")),
            ("coupe le son", ("volume", "0")),
            ("mets pause", ("musique", "pause")),
            ("chanson suivante", ("musique", "suivante")),
            ("mais la chanson suivante", ("musique", "suivante")),
            ("remets la musique", ("musique", "lecture")),
            ("va au bureau 3", ("bureau", "3")),
            ("va sur le bureau trois", ("bureau", "3")),
            ("quelle heure est-il ?", ("heure", "")),
            ("on est quel jour ?", ("date", "")),
            ("mode yandere", ("voix", "yandere")),
            ("reprends ta voix normale", ("voix", "normale")),
            ("Stop", ("stop", "")),
            ("tais-toi", ("stop", "")),
            ("arrête de m'écouter", ("couper", "")),
            ("bonne nuit", ("salut", "nuit")),
            ("je suis rentré", ("salut", "retour")),
        ]:
            self.assertEqual(mots.ordre(t), r, t)

    def test_pour_claude(self):
        for t in [
            "pourquoi le ciel est bleu",
            "ouvre Firefox et cherche des chaussures",
            "explique-moi le son d'une guitare",
            "supprime ce fichier",
            "écris un message à Gédéon",
        ]:
            self.assertIsNone(mots.ordre(t), t)

    def test_accord(self):
        self.assertIs(mots.accord("Oui, vas-y."), True)
        self.assertIs(mots.accord("Non, laisse."), False)
        self.assertIs(mots.accord("oui euh non"), False)
        self.assertIsNone(mots.accord("il fait beau"))

    def test_appli(self):
        a = {"Firefox": "x", "Visual Studio Code": "v", "Unreal Engine": "u", "Word": "w"}
        self.assertEqual(mots.trouver("firefox", a), "Firefox")
        self.assertEqual(mots.trouver("vs code", a), "Visual Studio Code")
        self.assertEqual(mots.trouver("unreal", a), "Unreal Engine")
        self.assertEqual(mots.trouver("fiat fox", a), "Firefox")
        for absent in ("photoshop", "photoshoppe"):
            self.assertIsNone(mots.trouver(absent, a | {"Photos": "p"}))


class Tete(unittest.TestCase):
    def test_lire(self):
        r = tete.lire('```json\n{"dire":"Voilà.","actions":[{"type":"cliquer","valeur":4}]}\n```')
        self.assertEqual(r, ("Voilà.", [("cliquer", "4")]))

    def test_refuse_l_inconnu(self):
        r = tete.lire('{"dire":"","actions":[{"type":"executer","valeur":"rm"},{"type":"site","valeur":"x"}]}')
        self.assertEqual(r[1], [])
        self.assertEqual(tete.lire("Bonjour.")[0], "Bonjour.")

    def test_consigne_nomme_l_utilisateur(self):
        self.assertIn("Il s'appelle Zoé.", tete.consigne("Zoé"))
        self.assertNotIn("appelle", tete.consigne(""))

    def test_appelle_wsl_sans_nom_de_compte(self):
        self.assertEqual(tete.CLAUDE[:5], ["wsl.exe", "--cd", "~", "-e", ".local/bin/h1c-tete"])

    def test_demande_avant(self):
        for a in [
            ("cliquer", "Supprimer la conversation"),
            ("cliquer", "Send message"),
            ("cliquer", "Payer 12 €"),
            ("cliquer", "Publier"),
            ("cliquer", "Vider la corbeille"),
            ("cliquer", "Passer la commande"),
            ("touche", "entree"),
            ("touche", "suppr"),
        ]:
            self.assertTrue(tete.grave(*a), a)
        for a in [("cliquer", "Nouvel onglet"), ("touche", "echap"), ("defiler", "bas"), ("cliquer", "Paysage")]:
            self.assertFalse(tete.grave(*a), a)

    def test_reponse_avec_image(self):
        ligne = json.loads(tete.message("Que vois-tu ?", b"abc"))
        genres = [c["type"] for c in ligne["message"]["content"]]
        self.assertEqual(genres, ["image", "text"])
        sortie = '{"type":"system"}\nbruit\n{"type":"result","is_error":false,"result":"{}"}'
        self.assertEqual(tete.resultat(sortie), "{}")
        self.assertEqual(tete.resultat('{"type":"result","is_error":true,"result":"x"}'), "")

    def test_mots_a_l_ecran(self):
        self.assertEqual(tete.pour_la_voix("**Oui** : va [ici](http://x.y) `ls`"), "Oui : va ici ls")


class Fichiers(unittest.TestCase):
    def test_trouve_sans_accent_ni_dossier_cache(self):
        with tempfile.TemporaryDirectory() as d:
            for f in ("Rapport d'été.pdf", "autre.txt", "node_modules/rapport été.pdf", ".git/rapport été.pdf"):
                os.makedirs(os.path.dirname(os.path.join(d, f)), exist_ok=True)
                open(os.path.join(d, f), "w").close()
            l = mains.chercher_fichiers("rapport ete", [d])
            self.assertEqual([os.path.basename(f) for f in l], ["Rapport d'été.pdf"])
            self.assertEqual(mains.chercher_fichiers(" ", [d]), [])

    def test_n_ouvre_pas_un_programme(self):
        m = mains.Mains()
        m.trouves = ["C:\\x\\installer.exe"]
        for n in ("1", "2", "a"):
            self.assertRaises(mains.Refus, m.fichier, n)


class Modes(unittest.TestCase):
    def test_change_de_mode(self):
        for t, v in {
            "passe en mode CTF": "ctf",
            "mode CTF web 1": "ctf web 1",
            "mets le mode I.A.": "ia",
            "mode combat 10": "combat 10",
            "reviens en mode normal": "normal",
            "quitte le mode": "normal",
        }.items():
            self.assertEqual(mots.ordre(t), ("mode", v), t)
        self.assertEqual(mots.ordre("Rappelle-moi à 15h d'appeler Léa."), ("rappel", "Rappelle-moi à 15h d'appeler Léa"))
        self.assertEqual(mots.ordre("mode yandere"), ("voix", "yandere"))
        self.assertIsNone(mots.ordre("mode avion"))


class Bouche(unittest.TestCase):
    def test_yandere(self):
        t = np.arange(44100) / 44100
        r = bouche.yandere(np.sin(2 * np.pi * 200 * t).astype("float32"))
        self.assertLessEqual(np.abs(r).max(), 1.0)
        s = np.abs(np.fft.rfft(r[:22050]))
        self.assertAlmostEqual(np.argmax(s) * 44100 / 22050, 240, delta=4)

    def test_phrases(self):
        l = bouche.phrases("Un. Deux ! Trois ? " + "mot " * 90)
        self.assertEqual(l[0], "Un. Deux ! Trois ?")
        self.assertTrue(all(len(p) <= 220 for p in l))


if __name__ == "__main__":
    unittest.main()
