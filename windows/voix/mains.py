import ctypes
import io
import json
import os
import subprocess
import time
import urllib.parse
from ctypes import wintypes

from mots import plat

u = ctypes.windll.user32
SANS_FENETRE = 0x08000000
BUREAUX = os.path.expandvars(r"%LOCALAPPDATA%\h1c\h1c-bureaux.exe")
INTERDITS = ("windowsterminal", "cmd", "powershell", "pwsh", "wt", "consent", "credentialuibroker", "keepass", "1password")
TOUCHES = {
    "entree": [0x0D], "echap": [0x1B], "tab": [0x09], "suppr": [0x2E], "retour": [0x08],
    "haut": [0x26], "bas": [0x28], "gauche": [0x25], "droite": [0x27],
    "ctrl+t": [0x11, 0x54], "ctrl+l": [0x11, 0x4C], "ctrl+f": [0x11, 0x46],
}  # fmt: skip
ETENDUES = {0x2E, 0x25, 0x26, 0x27, 0x28}


MAISON = os.path.expanduser("~")
DOSSIERS = ("OneDrive", "Desktop", "Documents", "Downloads", "Pictures", "Videos", "Music")
EVITES = {"node_modules", "target", "__pycache__", "venv", "env", "appdata", "library", "intermediate"}
LISIBLES = {
    ".pdf", ".txt", ".md", ".csv", ".doc", ".docx", ".xls", ".xlsx", ".ppt", ".pptx", ".odt", ".png", ".jpg", ".jpeg",
    ".gif", ".webp", ".mp3", ".wav", ".flac", ".m4a", ".mp4", ".mkv", ".mov", ".webm",
}  # fmt: skip


def chercher_fichiers(mots, dossiers, duree=5.0):
    cherches = plat(mots).split()
    fin, vus = time.monotonic() + duree, {}
    for d in dossiers:
        for ici, sous, noms in os.walk(d):
            sous[:] = [s for s in sous if s.lower() not in EVITES and s[0] not in ".$~"]
            for n in noms:
                if cherches and all(m in plat(n) for m in cherches):
                    f = os.path.join(ici, n)
                    vus[f] = os.path.getmtime(f)
            if time.monotonic() > fin:
                break
    return sorted(vus, key=vus.get, reverse=True)[:8]


class Interrompu(Exception):
    pass


class Refus(Exception):
    pass


class Clavier(ctypes.Structure):
    _fields_ = [("vk", wintypes.WORD), ("code", wintypes.WORD), ("genre", wintypes.DWORD), ("temps", wintypes.DWORD), ("plus", ctypes.c_size_t)]


class Souris(ctypes.Structure):
    _fields_ = [("x", wintypes.LONG), ("y", wintypes.LONG), ("donnee", wintypes.DWORD), ("genre", wintypes.DWORD), ("temps", wintypes.DWORD), ("plus", ctypes.c_size_t)]


class Choix(ctypes.Union):
    _fields_ = [("k", Clavier), ("m", Souris)]


class Entree(ctypes.Structure):
    _anonymous_ = ("c",)
    _fields_ = [("type", wintypes.DWORD), ("c", Choix)]


def envoyer(*l):
    t = (Entree * len(l))(*l)
    if u.SendInput(len(l), t, ctypes.sizeof(Entree)) != len(l):
        raise Refus("Windows m'empêche d'agir sur cette fenêtre.")


def touche(vk, haut=False, code=0):
    e = Entree(type=1)
    genre = (2 if haut else 0) | (4 if code else 0) | (1 if vk in ETENDUES else 0)
    e.k = Clavier(vk, code, genre, 0, 0)
    return e


def bouton(genre, donnee=0):
    e = Entree(type=0)
    e.m = Souris(0, 0, donnee & 0xFFFFFFFF, genre, 0, 0)
    return e


def curseur():
    p = wintypes.POINT()
    u.GetCursorPos(ctypes.byref(p))
    return p.x, p.y


def programme(h):
    pid = wintypes.DWORD()
    u.GetWindowThreadProcessId(h, ctypes.byref(pid))
    k = ctypes.windll.kernel32
    k.OpenProcess.restype = wintypes.HANDLE
    p = k.OpenProcess(0x1000, False, pid)
    if not p:
        return ""
    t, n = ctypes.create_unicode_buffer(520), wintypes.DWORD(520)
    k.QueryFullProcessImageNameW(wintypes.HANDLE(p), 0, t, ctypes.byref(n))
    k.CloseHandle(wintypes.HANDLE(p))
    return os.path.splitext(os.path.basename(t.value))[0].lower()


def applis():
    s = subprocess.run(
        ["powershell.exe", "-NoProfile", "-Command",
         "[Console]::OutputEncoding=[Text.Encoding]::UTF8; Get-StartApps | Select-Object Name,AppID | ConvertTo-Json -Compress"],
        capture_output=True, creationflags=SANS_FENETRE,
    )  # fmt: skip
    vus = {}
    for a in json.loads(s.stdout.decode("utf-8", "replace") or "[]"):
        nom = a["Name"]
        if not any(m in nom.lower() for m in ("uninstall", "désinstall", "readme", "website")):
            vus.setdefault(nom, a["AppID"])
    return vus


class Mains:
    CLIQUABLES = {
        "ButtonControl", "HyperlinkControl", "MenuItemControl", "TabItemControl", "ListItemControl", "CheckBoxControl",
        "EditControl", "ComboBoxControl", "RadioButtonControl", "TreeItemControl", "SplitButtonControl",
    }  # fmt: skip

    def __init__(self):
        u.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))
        self.pose = None
        self.vus = []
        self.fenetre = 0
        self.arret = False
        self.trouves = []

    def commencer(self):
        self.pose, self.arret, self.vus, self.fenetre = curseur(), False, [], 0

    def veiller(self):
        if self.arret:
            raise Interrompu
        x, y = curseur()
        if abs(x - self.pose[0]) > 4 or abs(y - self.pose[1]) > 4:
            raise Interrompu

    def attendre(self, duree):
        fin = time.monotonic() + duree
        while time.monotonic() < fin:
            self.veiller()
            time.sleep(0.02)

    def devant(self):
        h = u.GetForegroundWindow()
        if programme(h) in INTERDITS:
            raise Refus("Je ne touche pas à cette fenêtre, c'est trop sensible.")
        return h

    def ouvrir(self, cible):
        subprocess.Popen(["explorer.exe", f"shell:AppsFolder\\{cible}"])
        self.attendre(2.0)

    def site(self, adresse):
        os.startfile(adresse)
        self.attendre(2.5)

    def chercher(self, mots):
        self.site("https://www.google.com/search?q=" + urllib.parse.quote_plus(mots))

    def bureau(self, n):
        subprocess.run([BUREAUX, "aller", str(int(n))], creationflags=SANS_FENETRE)

    def regarder(self):
        import uiautomation as auto

        self.fenetre = self.devant()
        racine = auto.ControlFromHandle(self.fenetre)
        l, t = ctypes.windll.user32.GetSystemMetrics(0), ctypes.windll.user32.GetSystemMetrics(1)
        fin, file, self.vus, lignes = time.monotonic() + 4, [racine], [], []
        while file and time.monotonic() < fin and len(self.vus) < 120:
            self.veiller()
            c = file.pop(0)
            try:
                file += c.GetChildren()
                genre, nom, r = c.ControlTypeName, c.Name.strip(), c.BoundingRectangle
                if genre not in self.CLIQUABLES or not nom or c.IsOffscreen or not c.IsEnabled:
                    continue
                if genre == "EditControl" and c.IsPassword:
                    continue
            except Exception:
                continue
            x, y = (r.left + r.right) // 2, (r.top + r.bottom) // 2
            if r.right > r.left and r.bottom > r.top and 0 <= x < l and 0 <= y < t:
                self.vus.append((nom, x, y))
                lignes.append(f"{len(self.vus)}. {genre[:-7]} : {nom[:80]}")
        return f"Fenêtre : {racine.Name[:120]}\n" + "\n".join(lignes)

    def voir(self):
        from PIL import ImageGrab

        self.devant()
        photo = io.BytesIO()
        ImageGrab.grab().convert("RGB").save(photo, "JPEG", quality=80)
        return photo.getvalue()

    def fichiers(self, mots):
        self.trouves = chercher_fichiers(mots, [os.path.join(MAISON, d) for d in DOSSIERS])
        if not self.trouves:
            return "Aucun fichier trouvé."
        return "Fichiers :\n" + "\n".join(f"{i}. {os.path.relpath(f, MAISON)}" for i, f in enumerate(self.trouves, 1))

    def fichier(self, numero):
        i = int(numero) - 1 if str(numero).isdigit() else -1
        if not 0 <= i < len(self.trouves):
            raise Refus("Je n'ai pas retrouvé ce fichier.")
        if os.path.splitext(self.trouves[i])[1].lower() not in LISIBLES:
            raise Refus("Je n'ouvre pas ce genre de fichier toute seule.")
        os.startfile(self.trouves[i])
        self.attendre(1.5)

    def nom(self, numero):
        i = int(numero) - 1 if str(numero).isdigit() else -1
        if not 0 <= i < len(self.vus):
            raise Refus("Je n'ai pas trouvé où cliquer.")
        return self.vus[i][0]

    def aller(self, x, y):
        x0, y0 = self.pose
        n = max(12, min(40, int(((x - x0) ** 2 + (y - y0) ** 2) ** 0.5 / 28)))
        for i in range(1, n + 1):
            self.veiller()
            k = i / n
            k = k * k * (3 - 2 * k)
            u.SetCursorPos(round(x0 + (x - x0) * k), round(y0 + (y - y0) * k))
            self.pose = curseur()
            time.sleep(0.014)

    def cliquer(self, numero):
        self.nom(numero)
        _, x, y = self.vus[int(numero) - 1]
        if self.devant() != self.fenetre:
            raise Refus("La fenêtre a changé, je préfère m'arrêter.")
        self.aller(x, y)
        self.attendre(0.12)
        envoyer(bouton(0x0002), bouton(0x0004))
        self.attendre(0.9)

    def ecrire(self, texte):
        import uiautomation as auto

        self.devant()
        c = auto.GetFocusedControl()
        if c and c.ControlTypeName == "EditControl" and c.IsPassword:
            raise Refus("Je n'écris jamais dans un champ de mot de passe.")
        for lettre in " ".join(texte.split()):
            self.veiller()
            b = lettre.encode("utf-16-le")
            for i in range(0, len(b), 2):
                code = int.from_bytes(b[i : i + 2], "little")
                envoyer(touche(0, code=code), touche(0, True, code))
            time.sleep(0.012)

    def touche(self, nom):
        self.devant()
        vks = TOUCHES[nom]
        envoyer(*[touche(v) for v in vks], *[touche(v, True) for v in reversed(vks)])
        self.attendre(0.7)

    def defiler(self, sens):
        self.devant()
        for _ in range(5):
            self.veiller()
            envoyer(bouton(0x0800, 120 if sens == "haut" else -120))
            time.sleep(0.05)
        self.attendre(0.3)
