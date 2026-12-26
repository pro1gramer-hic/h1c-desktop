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
