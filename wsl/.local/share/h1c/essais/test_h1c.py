import os
import subprocess
import pytest
from conftest import BIN


@pytest.fixture
def h1c(tmp_path):
    dossier = tmp_path / "AppData/Local/h1c"
    dossier.mkdir(parents=True)
    barre = dossier / "h1c-barre.exe"
    barre.write_text('#!/bin/sh\necho "recu:$*"\n')
    barre.chmod(0o755)
    env = {**os.environ, "H1C_UTILISATEUR": str(tmp_path)}
    return lambda *mots: subprocess.run(["bash", BIN / "h1c", *mots], env=env, capture_output=True, text=True, timeout=10)


@pytest.mark.parametrize("vue", ["veille", "reglages", "raccourcis"])
def test_vue_envoyee_a_la_barre(h1c, vue):
    r = h1c(vue)
    assert (r.returncode, r.stdout) == (0, f"recu:{vue}\n")


def test_raccourcis_dans_l_aide(h1c):
    assert "| raccourcis" in h1c("aide").stdout


def test_raccourcis_refuse_un_mot_en_trop(h1c):
    assert h1c("raccourcis", "x").returncode == 1


def test_eteindre_la_barre_laisse_une_marque(h1c, tmp_path):
    r = h1c("barre", "off")
    assert (r.returncode, r.stdout) == (0, "recu:quitter\n")
    assert (tmp_path / "AppData/Local/h1c/arret-barre").exists()


def test_rallumer_la_barre_retire_la_marque(h1c, tmp_path):
    marque = tmp_path / "AppData/Local/h1c/arret-barre"
    marque.touch()
    assert h1c("barre", "on").returncode == 0
    assert not marque.exists()


def test_eteindre_les_bureaux_laisse_une_marque(h1c, tmp_path):
    dossier = tmp_path / "AppData/Local/h1c"
    (dossier / "h1c-bureaux.exe").write_text("#!/bin/sh\n")
    (dossier / "h1c-bureaux.exe").chmod(0o755)
    assert h1c("bureaux", "off").returncode == 0
    assert (dossier / "arret-bureaux").exists()
    assert h1c("bureaux", "on").returncode == 0
    assert not (dossier / "arret-bureaux").exists()
