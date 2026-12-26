import collections
import os
import queue

import numpy as np
import sherpa_onnx

HZ = 16000
PAS = 512
AVANT = 12
FIN = 20
GUET = AVANT + int(2.4 * HZ / PAS)
LONG = int(16 * HZ / PAS)
MORT = int(20 * HZ / PAS)


class Oreille:
    def __init__(self, dossier):
        o = f"{dossier}\\oreille\\"
        self.moteur = sherpa_onnx.OfflineRecognizer.from_transducer(
            encoder=o + "encoder.int8.onnx",
            decoder=o + "decoder.int8.onnx",
            joiner=o + "joiner.int8.onnx",
            tokens=o + "tokens.txt",
            num_threads=4,
            model_type="nemo_transducer",
            decoding_method="modified_beam_search",
            max_active_paths=4,
            hotwords_file=os.path.join(os.path.dirname(os.path.abspath(__file__)), "nom.txt"),
            hotwords_score=2.5,
        )
        g = f"{dossier}\\garde\\"
        self.garde = sherpa_onnx.OnlineRecognizer.from_transducer(
            encoder=g + "encoder.onnx",
            decoder=g + "decoder.onnx",
            joiner=g + "joiner.onnx",
            tokens=g + "tokens.txt",
            num_threads=1,
        )
        c = sherpa_onnx.VadModelConfig()
        c.silero_vad.model = f"{dossier}\\silero_vad.onnx"
        c.silero_vad.threshold = 0.5
        c.sample_rate = HZ
        self.vad = sherpa_onnx.VadModel.create(c)

    def ecrire(self, son):
        f = self.moteur.create_stream()
        f.accept_waveform(HZ, np.concatenate([son, np.zeros(HZ // 4, "float32")]))
        self.moteur.decode_stream(f)
        return f.result.text.strip()


class Guet:
    def __init__(self, moteur):
        self.moteur = moteur
        self.flux = moteur.create_stream()

    def suivre(self, son):
        self.flux.accept_waveform(HZ, son)
        while self.moteur.is_ready(self.flux):
            self.moteur.decode_stream(self.flux)
        return self.moteur.get_result(self.flux)


class Decoupe:
    def __init__(self, oreille, appelee, entendue):
        self.oreille = oreille
        self.appelee = appelee
        self.entendue = entendue
        self.vider()

    def vider(self):
        self.avant = collections.deque(maxlen=AVANT)
        self.morceaux = []
        self.calme = 0
        self.guet = None
        self.garde = ""
        self.entendu = False
        self.perdue = False
        self.oreille.vad.reset()

    def ajouter(self, pas, libre):
        parle = self.oreille.vad.is_speech(pas)
        if not self.morceaux:
            self.avant.append(pas)
            if parle:
                self.morceaux = list(self.avant)
                self.avant.clear()
                self.calme = 0
            return
        self.calme = 0 if parle else self.calme + 1
        if not self.perdue:
            self.morceaux.append(pas)
            self.guetter(libre)
        if self.calme >= FIN or len(self.morceaux) >= LONG:
            son, garde, oui = np.concatenate(self.morceaux), self.garde, self.entendu
            self.vider()
            if oui and len(son) > (AVANT + FIN + 5) * PAS:
                self.entendue(self.oreille.ecrire(son), garde)

    def guetter(self, libre):
        if libre and self.guet is None:
            self.entendu = True
            return
        if self.guet is None:
            self.guet = Guet(self.oreille.garde)
            self.garde = self.guet.suivre(np.concatenate(self.morceaux))
        else:
            self.garde = self.guet.suivre(self.morceaux[-1])
        if self.entendu:
            return
        fini = self.calme >= FIN
        self.entendu = self.appelee(self.garde, fini)
        self.perdue = not self.entendu and (fini or len(self.morceaux) >= GUET)


class Micro:
    def __init__(self):
        self.file = queue.Queue(maxsize=400)
        self.flux = None
        self.muets = 0

    def recevoir(self, donnees, _n, _temps, _etat):
        self.muets = 0 if donnees.any() else self.muets + 1
        if not self.file.full():
            self.file.put(donnees[:, 0].copy())

    def mort(self):
        return self.muets >= MORT

    def renouer(self):
        import sounddevice as sd

        self.fermer()
        sd._terminate()
        sd._initialize()

    def ouvrir(self):
        import sounddevice as sd

        if self.flux is None:
            self.muets = 0
            self.flux = sd.InputStream(samplerate=HZ, channels=1, blocksize=PAS, dtype="float32", callback=self.recevoir)
            self.flux.start()

    def fermer(self):
        f, self.flux = self.flux, None
        if f is not None:
            f.close()
        self.vider()

    def vider(self):
        while not self.file.empty():
            self.file.get_nowait()
