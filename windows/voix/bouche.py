import re
import threading
import time

import numpy as np
import sounddevice as sd

HZ = 44100
AIGU = 1.2


def phrases(t):
    lot, sortie = "", []
    for p in re.findall(r"[^.!?…]+[.!?…]*\s*", t):
        p = p.strip()
        while len(p) > 220:
            coupe = p.rfind(" ", 0, 220)
            coupe = coupe if coupe > 0 else 220
            sortie += [lot] * bool(lot) + [p[:coupe]]
            lot, p = "", p[coupe:].strip()
        if lot and len(lot) + len(p) > 90:
            sortie.append(lot)
            lot = p
        else:
            lot = f"{lot} {p}".strip()
    return sortie + [lot] * bool(lot)


def yandere(son):
    n = int(len(son) / AIGU)
    s = np.interp(np.arange(n) * AIGU, np.arange(len(son)), son).astype("float32")
    r = np.concatenate([s, np.zeros(HZ // 2, "float32")])
    for retard, force in [(0.09, 0.28), (0.19, 0.16), (0.31, 0.08)]:
        d = int(retard * HZ)
        r[d : d + n] += s[: len(r) - d] * force
    return r * min(1.0, 0.95 / max(float(np.abs(r).max()), 1e-6))


class Bouche:
    def __init__(self, dossier, niveau):
        from supertonic import TTS

        self.moteur = TTS(model_dir=dossier, auto_download=False, intra_op_num_threads=4)
        self.style = self.moteur.get_voice_style("F3")
        self.voix = "normale"
        self.niveau = niveau
        self.garde = {}
        self.silence = threading.Event()
        self.jusqu_a = 0.0
        self.joue = False

    def fabriquer(self, texte, langue):
        cle = (texte, langue, self.voix)
        if cle in self.garde:
            return self.garde[cle]
        folle = self.voix == "yandere"
        vite = 1.05 / AIGU if folle else 1.05
        r = self.moteur.synthesize(texte, voice_style=self.style, lang=langue, speed=vite, total_steps=5)
        son = np.asarray(r[0], "float32").ravel()
        son = yandere(son) if folle else son
        if len(texte) < 40 and len(self.garde) < 40:
            self.garde[cle] = son
        return son

    def dire(self, texte, langue="fr"):
        self.silence.clear()
        for p in phrases(texte):
            if self.silence.is_set():
                return
            self.jouer(self.fabriquer(p, langue))

    def jouer(self, son):
        pas = HZ // 25
        self.joue = True
        try:
            with sd.OutputStream(samplerate=HZ, channels=1, dtype="float32") as sortie:
                for i in range(0, len(son), pas):
                    if self.silence.is_set():
                        break
                    m = son[i : i + pas]
                    self.niveau(float(np.sqrt(np.mean(m**2))))
                    sortie.write(m.reshape(-1, 1))
        finally:
            self.niveau(0.0)
            self.jusqu_a = time.monotonic() + 0.35
            self.joue = False

    def occupee(self):
        return self.joue or time.monotonic() < self.jusqu_a

    def taire(self):
        self.silence.set()
