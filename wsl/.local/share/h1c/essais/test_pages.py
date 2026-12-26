import datetime
import importlib.machinery
import importlib.util
import json
import pathlib
import threading
import time

import pytest

from conftest import charger

p = charger("h1c-pages")
ICI = datetime.datetime(2026, 12, 25, 14, 0)


@pytest.fixture(autouse=True)
def salle(tmp_path, monkeypatch):
    monkeypatch.setattr(p, "SALLE", tmp_path / "salle")
    monkeypatch.setattr(p, "CARNET", tmp_path / "carnet.json")
    monkeypatch.setattr(p, "DEMANDES", tmp_path / "attente")
    monkeypatch.setattr(p, "WINDOWS", tmp_path)
    return tmp_path


@pytest.mark.parametrize("phrase, quand, quoi", [
    ("rappelle-moi à 15 h d'appeler Léa", "2026-12-25 15:00", "appeler Léa"),
    ("à 9h30 sport", "2026-12-26 09:30", "sport"),
    ("dans 10 min sortir le riz", "2026-12-25 14:10", "sortir le riz"),
    ("dans deux heures appeler maman", "2026-12-25 16:00", "appeler maman"),
    ("demain à 8 h réviser openEuler", "2026-12-26 08:00", "réviser openEuler"),
    ("lundi à midi manger avec Sam", "2026-12-28 12:00", "manger avec Sam"),
    ("le 27/12 à 22h envoyer FSP", "2026-12-27 22:00", "envoyer FSP"),
    ("le 3 janvier payer", "2027-01-03 09:00", "payer"),
    ("vendredi rendre le rapport", "2027-01-01 09:00", "rendre le rapport"),
])  # fmt: skip
def test_comprend_les_moments(phrase, quand, quoi):
    q, t, _ = p.moment(phrase, ICI)
    assert (f"{q:%Y-%m-%d %H:%M}", t) == (quand, quoi)


@pytest.mark.parametrize("phrase", ["appeler Léa", "à 27 h dormir", "le 31/2 rien", ""])
def test_sans_moment_valable(phrase):
    assert p.moment(phrase, ICI)[0] is None


def test_range_la_journee():
    d = {
        "items": [
            {"id": "a", "kind": "todo", "date": "2026-12-25", "start_time": None, "done": True, "title": "Fait"},
            {"id": "b", "kind": "event", "date": "2026-12-25", "start_time": "10:00", "end_time": "13:00", "done": False, "title": "Cours"},
            {"id": "c", "kind": "todo", "date": "2026-12-26", "start_time": None, "done": False, "title": "Demain"},
        ],
        "deadlines": [
            {"id": "t", "kind": "task", "date": "2026-12-25", "title": "C++", "project_name": "Radar", "status": "a_faire"},
            {"id": "m", "kind": "milestone", "date": "2026-12-25", "title": "Jalon"},
        ],
    }
    j = ICI.date()
    assert list(p.ranger_journee(d, j, j, j)) == [
        ("", "heure", "Cours", "10:00 à 13:00", ""),
        ("agenda:a:0", "fait", "Fait", "", ""),
        ("projet:t:1", "afaire", "C++", "Radar", ""),
    ]


def test_un_rappel_arrive_cote_windows(salle):
    assert "sortir le riz" in p.faire_carnet("rappelle", "dans 10 min sortir le riz")
    l = (salle / "rappels").read_text().split("\t")
    assert 590 < int(l[0]) - time.time() < 610 and l[1] == "sortir le riz\n"
    n = p.lire(p.CARNET, {})["rappels"][0]["id"]
    p.faire_carnet(f"rappel:{n}", "")
    assert (salle / "rappels").read_text() == ""


def test_notes_et_habitudes(capsys):
    p.faire_carnet("notes", "")
    p.faire_carnet("ecris", "acheter | du riz")
    n = p.lire(p.CARNET, {})["notes"][0]["id"]
    p.faire_carnet(f"note:{n}", "")
    p.carnet()
    s = capsys.readouterr().out
    assert "texte\tacheter / du riz" in s and f"efface:{n}|Supprimer|0" in s
    p.faire_carnet(f"efface:{n}", "")
    p.faire_carnet("habitudes", "")
    p.faire_carnet("habitude", "Lire")
    h = p.lire(p.CARNET, {})["habitudes"][0]["id"]
    p.faire_carnet(f"tenue:{h}", "")
    p.carnet()
    assert "fait\tLire\t1 jour d’affilée" in capsys.readouterr().out
    assert p.faire_carnet("habitude", "retire course") == "Je ne trouve pas cette habitude."
    p.faire_carnet("habitude", "retire lire")
    assert p.lire(p.CARNET, {})["habitudes"] == []


def test_temps_de_travail_sans_les_pauses():
    t = datetime.datetime(2026, 12, 25, 10).timestamp()
    assert p.secondes_par_jour([t, t + 60, t + 200, t + 5000, t + 5100]) == {"2026-12-25": 300}


@pytest.mark.parametrize("mot, attendu", [("oui", "allow"), ("non", "deny")])
def test_repondre_a_une_demande(mot, attendu, salle):
    r = []
    d = {"tool_name": "Bash", "tool_input": {"command": "rm x"}, "cwd": "/home/moi/hack"}
    fil = threading.Thread(target=lambda: r.append(p.demande(json.dumps(d), 5, 0.02)))
    fil.start()
    time.sleep(0.2)
    (n, vue), = p.en_attente()
    assert (vue["outil"], vue["quoi"], vue["dossier"]) == ("Bash", "rm x", "hack")
    assert (salle / "demandes").exists()
    p.faire_agents(f"{mot}:{n}", "")
    fil.join()
    assert r[0]["behavior"] == attendu
    assert list(p.DEMANDES.iterdir()) == []


def test_sans_reponse_le_terminal_decide():
    d = json.dumps({"tool_name": "Bash", "tool_input": {"command": "ls"}})
    assert p.demande(d, 0.1, 0.02) is None
    assert p.demande("{coupé") is None
    assert p.demande(json.dumps({"tool_name": "AskUserQuestion", "tool_input": {}})) is None


def test_reponse_a_une_demande_inconnue():
    assert p.faire_agents("oui:../../x", "") == "" and p.faire_agents("oui:abc", "") == ""


def test_un_brouillon_ne_prend_quune_vraie_adresse():
    d = {"objet": "Bonjour\nBcc: x@y.z", "texte": "Salut"}
    assert p.lettre(d | {"a": "lea@a.bj"})["To"] == "lea@a.bj"
    m = p.lettre(d | {"a": "Léa"})
    assert m["To"] is None and m["Bcc"] is None


def test_derniers_gestes(tmp_path):
    f = tmp_path / "s.jsonl"
    l = [{"message": {"role": "assistant", "content": [{"type": "tool_use", "name": "Edit", "input": {"file_path": "/a/b.rs"}}]}},
         {"message": {"role": "user", "content": "x"}},
         {"message": {"role": "assistant", "content": [{"type": "text", "text": "Fini\nici"}]}}]  # fmt: skip
    f.write_text("coupé\n" + "\n".join(map(json.dumps, l)))
    assert p.derniers(f) == [("Modifie", "b.rs"), ("Dit", "Fini ici")]


def test_une_demande_abandonnee_disparait():
    p.DEMANDES.mkdir()
    p.ecrire(p.DEMANDES / "ab.json", {"outil": "Bash", "quoi": "x", "dossier": "y", "quand": time.time(), "pid": 2**30})
    assert list(p.en_attente()) == [] and list(p.DEMANDES.iterdir()) == []


def test_explique_le_dernier_code(monkeypatch):
    monkeypatch.setattr(p, "claude", lambda *a: "Notion : boucle")
    e = json.dumps({"code": "for x in y: pass", "file": "a.py", "language": "python"})
    p.retiens(e)
    p.faire_code("ouvre", "")
    assert p.lire(p.SALLE / "code.json", {})["texte"] == "Notion : boucle"
    p.retiens(e)
    assert p.lire(p.SALLE / "code.json", {})["texte"]
    p.retiens("{")


def test_space_recoit_les_bons_champs(monkeypatch):
    envois = []

    class Faux:
        def appel(self, m, chemin, corps=None):
            envois.append((m, chemin, corps))

    monkeypatch.setattr(p, "Space", Faux)
    p.faire_journee("ajoute", "demain à 15 h appeler Léa")
    p.faire_journee("ajoute", "réviser openEuler")
    p.faire_journee("agenda:abc-1:1", "")
    p.faire_journee("projet:abc-2:0", "")
    p.faire_journee("agenda:../x:1", "")
    a, b, c, d = envois
    assert (a[2]["kind"], a[2]["start_time"], a[2]["end_time"], a[2]["title"]) == ("event", "15:00", "16:00", "appeler Léa")
    assert (b[2]["kind"], b[2]["date"], b[2]["start_time"]) == ("todo", str(datetime.date.today()), None)
    assert c == ("PATCH", "/api/agenda/items/abc-1", {"done": True})
    assert d == ("PATCH", "/api/tasks/abc-2", {"status": "a_faire"})


def test_trouve_le_profil_windows(tmp_path):
    (tmp_path / "Zoe/AppData/Local/h1c").mkdir(parents=True)
    (tmp_path / "Autre").mkdir()
    assert p.profil(None, tmp_path) == tmp_path / "Zoe"
    assert p.profil("/ailleurs", tmp_path) == pathlib.Path("/ailleurs")


def test_le_brouillon_est_signe_du_prenom(salle):
    assert "sans signature" in p.redige()
    (salle / "prenom").write_text("Zoé\n")
    assert "signe Zoé" in p.redige()
