import os
import sys
import wave

import numpy as np
from bouche import HZ, Bouche

VOIX = r"G:\ilot\voix-modeles\supertonic3"
SORTIE = os.path.expandvars(r"%LOCALAPPDATA%\h1c\phrases")
PHRASES = {
    "ouverture": "お帰りなさいませ、ご主人様。",
    "verrou": "行ってらっしゃいませ、ご主人様。",
    "fermeture": "さようなら、ご主人様。",
    "veille": "おやすみなさいませ、ご主人様。",
    "combat": "戦闘モード、起動。",
    "finCombat": "任務完了。お疲れ様でした。",
    "batterie": "充電をお願いいたします。",
}


def enregistrer(nom, son):
    with wave.open(os.path.join(SORTIE, nom + ".wav"), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(HZ)
        w.writeframes((np.clip(son, -1, 1) * 32767).astype("<i2").tobytes())


if __name__ == "__main__":
    os.makedirs(SORTIE, exist_ok=True)
    bouche = Bouche(VOIX, lambda _: None)
    for bouche.voix in ("normale", "yandere"):
        for cle, texte in PHRASES.items():
            son = bouche.fabriquer(texte, "ja")
            enregistrer(f"{bouche.voix}-{cle}", son)
            print(bouche.voix, cle, f"{len(son) / HZ:.1f} s", file=sys.stderr)
