import importlib.machinery, importlib.util, os, pathlib, subprocess, sys
import pytest

sys.dont_write_bytecode = True
BIN = pathlib.Path(__file__).parents[3] / "bin"


def charger(nom):
    chargeur = importlib.machinery.SourceFileLoader(nom.replace("-", "_"), str(BIN / nom))
    module = importlib.util.module_from_spec(importlib.util.spec_from_loader(chargeur.name, chargeur))
    chargeur.exec_module(module)
    return module


class Banc:
    def __init__(self, racine):
        self.maison = racine / "maison"
        self.windows = racine / "Moi"
        self.barre = self.windows / "AppData/Local/h1c"
        self.missions = self.windows / "Documents/CTF"
        self.etat = self.maison / ".local/state/h1c/cible"
        self.maison.mkdir()
        self.barre.mkdir(parents=True)
        self.env = {**os.environ, "HOME": str(self.maison), "H1C_UTILISATEUR": str(self.windows)}

    def mission(self, *mots, **options):
        return subprocess.run(
            [BIN / "h1c-mission", *mots], env=self.env, capture_output=True, text=True, timeout=30, **options
        )


@pytest.fixture
def banc(tmp_path):
    return Banc(tmp_path)
