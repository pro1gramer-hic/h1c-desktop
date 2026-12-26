import importlib.machinery
import importlib.util
import json
import pathlib

from conftest import charger

ciel = charger("h1c-ciel")


def test_ne_garde_que_les_sessions_ouvertes_dans_un_atelier(tmp_path):
    for i, d in enumerate([
        {"pid": 1, "tmux": "bureau:@0.%0", "status": "waiting", "statusUpdatedAt": 5000},
        {"pid": 2, "tmux": "labo:@1.%2", "status": "idle", "statusUpdatedAt": 7999},
        {"pid": 3, "tmux": "mort:@1.%2", "status": "busy", "statusUpdatedAt": 1},
        {"pid": 4, "status": "busy", "statusUpdatedAt": 1},
        {"pid": 5, "tmux": "x:@1", "status": "inconnu", "statusUpdatedAt": 1},
    ]):
        (tmp_path / f"{i}.json").write_text(json.dumps(d))
    (tmp_path / "z.json").write_text("{coupé")
    assert ciel.postes(tmp_path, lambda d: d["pid"] != 3) == "bureau\tattend\t5\nlabo\tpret\t7\n"


def test_un_pid_repris_par_un_autre_ne_compte_pas():
    assert not ciel.vivante({"pid": 1, "procStart": "-1"})
    assert not ciel.vivante({"pid": 2**30, "procStart": "1"})


def test_trouve_le_profil_windows(tmp_path):
    (tmp_path / "Zoe/AppData/Local/h1c").mkdir(parents=True)
    (tmp_path / "Autre").mkdir()
    assert ciel.profil(None, tmp_path) == tmp_path / "Zoe"
    assert ciel.profil("/ailleurs", tmp_path) == pathlib.Path("/ailleurs")
