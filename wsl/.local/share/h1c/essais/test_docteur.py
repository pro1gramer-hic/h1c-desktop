import os, pathlib, subprocess, types
import pytest
from conftest import BIN, charger

d = charger("h1c-docteur")


@pytest.fixture
def poste(tmp_path, monkeypatch):
    maison, barre = tmp_path / "maison", tmp_path / "barre"
    (maison / ".local/bin").mkdir(parents=True)
    (maison / ".config/h1c").mkdir(parents=True)
    barre.mkdir()
    monkeypatch.setattr(d, "MAISON", maison)
    monkeypatch.setattr(d, "BARRE", barre)
    monkeypatch.setattr(d, "MISSION", maison / ".local/state/h1c/cible")
    reponses, appels = {}, []

    def lancer(*mots):
        appels.append([str(m) for m in mots])
        ligne = " ".join(appels[-1])
        return next((r for cle, r in reponses.items() if cle in ligne), (0, ""))

    monkeypatch.setattr(d, "lancer", lancer)
    return types.SimpleNamespace(maison=maison, barre=barre, reponses=reponses, appels=appels)


def etats(constats):
    return [c.etat for c in constats]


TACHES = '"h1c-barre.exe","1","Console","1","1 Ko"\n'


def test_programme_eteint_se_rallume(poste):
    (poste.barre / "h1c-barre.exe").touch()
    (poste.barre / "h1c-bureaux.exe").touch()
    poste.reponses["tasklist"] = (0, TACHES)
    barre, bureaux = d.programmes()
    assert (barre.etat, bureaux.etat) == ("bon", "panne")
    bureaux.reparer()
    assert poste.appels[-1][-2:] == ["bureaux", "on"]


def test_programme_absent_ne_se_repare_pas(poste):
    poste.reponses["tasklist"] = (0, TACHES)
    assert all(c.etat == "panne" and not c.reparer for c in d.programmes())


def test_windows_muet_ne_rallume_rien(poste):
    (poste.barre / "h1c-barre.exe").touch()
    (poste.barre / "h1c-bureaux.exe").touch()
    poste.reponses["tasklist"] = (127, "")
    (c,) = d.programmes()
    assert c.etat == "panne" and not c.reparer


def test_demarrage(poste):
    poste.reponses["StartupApproved"] = (0, "    h1c-barre    REG_BINARY    030000\n")
    poste.reponses["CurrentVersion\\Run"] = (0, "    h1c-barre    REG_SZ    x\n    h1c-bureaux    REG_SZ    y\n")
    (c,) = d.demarrage()
    assert c.etat == "attention" and not c.reparer
    poste.reponses["StartupApproved"] = (0, "    h1c-barre    REG_BINARY    020000\n")
    assert etats(d.demarrage()) == ["bon"]
    poste.reponses["CurrentVersion\\Run"] = (0, "    h1c-barre    REG_SZ    x\n")
    (c,) = d.demarrage()
    assert c.etat == "panne"
    c.reparer()
    assert poste.appels[-1][-2:] == ["demarrage", "on"]


def test_commande_non_executable(poste):
    for n in d.COMMANDES:
        (poste.maison / ".local/bin" / n).write_text("")
        (poste.maison / ".local/bin" / n).chmod(0o755)
    assert etats(d.commandes()) == ["bon"]
    f = poste.maison / ".local/bin/h1c-ciel"
    f.chmod(0o644)
    (c,) = d.commandes()
    c.reparer()
    assert os.access(f, os.X_OK) and etats(d.commandes()) == ["bon"]
    f.unlink()
    (c,) = d.commandes()
    assert c.etat == "panne" and not c.reparer


def test_liens_casses_signales_sans_y_toucher(poste):
    lien = poste.maison / ".local/bin/vieux"
    lien.symlink_to("/nulle/part")
    (c,) = d.liens()
    assert c.etat == "attention" and "vieux" in c.detail and not c.reparer and lien.is_symlink()


def test_reglages(poste):
    (poste.maison / ".config/h1c/services.json").write_text('[{"nom": "a", "site": "b"}]')
    (poste.barre / "regles").write_text("sons=oui\n")
    (poste.barre / "mode").write_text("mode=ctf\n")
    assert etats(d.reglages()) == ["bon"]
    (poste.maison / ".config/h1c/services.json").write_text("{")
    (poste.barre / "mode").write_text("mode=bizarre\n")
    c = d.reglages()
    assert etats(c) == ["attention", "attention"] and not any(x.reparer for x in c)


@pytest.mark.parametrize("libre, etat", [(3, "panne"), (15, "attention"), (100, "bon")])
def test_disque(poste, monkeypatch, libre, etat):
    monkeypatch.setattr(d.shutil, "disk_usage", lambda p: types.SimpleNamespace(free=libre * 2**30))
    assert set(etats(d.disque())) == {etat}


def test_claude(poste):
    poste.reponses["auth status"] = (0, '{"loggedIn": true, "email": "secret@x.fr"}')
    (c,) = d.claude()
    assert c.etat == "bon" and "secret" not in c.detail
    poste.reponses["auth status"] = (1, '{"loggedIn": false}')
    assert etats(d.claude()) == ["panne"]
    poste.reponses["auth status"] = (0, "pas du json")
    assert etats(d.claude()) == ["panne"]


def test_mission_desaccordee_se_recale(poste):
    assert etats(d.mission()) == ["bon"]
    (poste.barre / "cible").write_text("10.0.0.1\tvieux\n")
    (c,) = d.mission()
    c.reparer()
    assert not (poste.barre / "cible").exists()
    dossier = poste.maison / "m"
    dossier.mkdir()
    d.MISSION.parent.mkdir(parents=True)
    d.MISSION.write_text(f"10.0.0.2\tm\t{dossier}\t2026-01-01 00:00:00\n")
    (c,) = d.mission()
    c.reparer()
    assert (poste.barre / "cible").read_bytes() == b"10.0.0.2\tm\n" and etats(d.mission()) == ["bon"]
    dossier.rmdir()
    (c,) = d.mission()
    assert c.etat == "attention" and not c.reparer


def test_terminal(poste):
    (poste.maison / ".zshrc").write_text("export CLE=tressecret\n")
    (c,) = d.terminal()
    assert c.etat == "attention" and not c.reparer and "tressecret" not in c.detail
    (poste.maison / ".zshrc").write_text(d.LIGNE + "\n")
    (poste.maison / ".config/h1c/mission.zsh").touch()
    assert etats(d.terminal()) == ["bon"]
    poste.reponses["zsh -n"] = (1, "")
    assert etats(d.terminal()) == ["panne"]


def test_reparer_seulement_sur_demande(poste, monkeypatch, capsys):
    fait = []
    etat = {"n": "panne"}

    def controle():
        reparer = (lambda: (fait.append(1), etat.update(n="bon"))) if etat["n"] == "panne" else None
        return [d.Constat(etat["n"], "Sujet", "détail", reparer)]

    monkeypatch.setattr(d, "CONTROLES", [controle])
    assert d.consulter([]) == 1 and not fait
    assert "h1c docteur reparer" in capsys.readouterr().out
    assert d.consulter(["reparer"]) == 0 and fait == [1]


def test_un_controle_qui_plante_ne_cache_pas_les_autres(poste, monkeypatch, capsys):
    monkeypatch.setattr(d, "CONTROLES", [lambda: 1 / 0, lambda: [d.Constat("bon", "Autre", "va bien")]])
    assert d.consulter([]) == 1
    assert "Autre" in capsys.readouterr().out


def test_tmux_vrai_fichier_et_fichier_casse(tmp_path):
    avant = set(pathlib.Path(f"/tmp/tmux-{os.getuid()}").iterdir())
    vrai = pathlib.Path.home() / ".config/atelier/tmux.conf"
    assert d.tmux_accepte(vrai)
    faux = tmp_path / "tmux.conf"
    faux.write_text("set -g nimporte quoi\n")
    assert not d.tmux_accepte(faux)
    assert set(pathlib.Path(f"/tmp/tmux-{os.getuid()}").iterdir()) == avant


def test_aide_de_h1c_connait_les_nouvelles_commandes():
    aide = subprocess.run([BIN / "h1c", "aide"], capture_output=True, text=True).stdout
    for mot in ("h1c cible", "h1c preuve", "h1c rapport", "h1c docteur"):
        assert mot in aide


def test_trouve_le_profil_windows(tmp_path):
    (tmp_path / "Zoe/AppData/Local/h1c").mkdir(parents=True)
    (tmp_path / "Autre").mkdir()
    assert d.profil(None, tmp_path) == tmp_path / "Zoe"
    assert d.profil("/ailleurs", tmp_path) == pathlib.Path("/ailleurs")
