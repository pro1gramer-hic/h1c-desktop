import pathlib
import hashlib, json, os, pty, re, select, subprocess
import pytest
from conftest import BIN, charger

m = charger("h1c-mission")
NMAP = """Starting Nmap 7.94
Nmap scan report for boite.htb (10.0.0.5)
PORT     STATE         SERVICE VERSION
22/tcp   open          ssh     OpenSSH 9.6 | <b>x</b>
53/udp   open|filtered domain
80/tcp   open          http
443/tcp  closed        https
Nmap done
"""


@pytest.mark.parametrize("a", ["10.0.0.5", "127.0.0.1", "10.10.0.0/16", "::1", "fe80::1/64", "boite.htb", "localhost"])
def test_adresse_acceptee(a):
    assert m.adresse_sure(a) == a


@pytest.mark.parametrize(
    "a",
    ["", "-oN", "a b", "a;id", "$(id)", "`id`", "1.2.3.999", "1.2.3", "10.0.0.0/99", "a\nb", "a\n", "fe80::1%$(id)",
     "http://x", "a..b", "é.fr", "x" * 64 + ".fr"],
)  # fmt: skip
def test_adresse_refusee(a):
    with pytest.raises(m.Refus):
        m.adresse_sure(a)


@pytest.mark.parametrize("n", ["web 1", "Épreuve-2", "a.b_c"])
def test_nom_accepte(n):
    assert m.nom_sur(n) == n


@pytest.mark.parametrize(
    "n", ["", ".", "..", "../x", "a/b", "a\\b", "a:b", "-x", "a.", "a ", " a", "a\tb", "a\n", "$(id)", "nul", "CON.txt", "x" * 61]
)
def test_nom_refuse(n):
    with pytest.raises(m.Refus):
        m.nom_sur(n)


def test_cible_ouvre_puis_ferme(banc):
    assert "Aucune mission" in banc.mission("cible").stdout
    assert banc.mission("cible", "10.0.0.5", "web", "1").returncode == 0
    d = banc.missions / "web 1"
    assert (banc.barre / "cible").read_bytes() == b"10.0.0.5\tweb 1\n"
    assert banc.etat.read_text().split("\t")[:3] == ["10.0.0.5", "web 1", str(d)]
    assert banc.etat.stat().st_mode & 0o777 == 0o600
    assert {p.name for p in d.iterdir()} == {".mission.json", "notes.md", "scans", "butin", "captures", "preuves"}
    vue = banc.mission("cible").stdout
    assert "10.0.0.5" in vue and "web 1" in vue
    assert banc.mission("cible", "fin").returncode == 0
    assert not (banc.barre / "cible").exists() and not banc.etat.exists()
    assert json.loads((d / ".mission.json").read_text())["fin"]
    assert banc.mission("cible", "fin").returncode == 1


def test_cible_refusee_ne_change_rien(banc):
    r = banc.mission("cible", "$(id)", "x")
    assert r.returncode == 1 and "adresse" in r.stderr.lower()
    assert not banc.missions.exists() and not banc.etat.exists()


def test_reprise_garde_debut_et_notes(banc):
    banc.mission("cible", "10.0.0.5", "a")
    f = banc.missions / "a/.mission.json"
    avant = {**json.loads(f.read_text()), "debut": "2026-01-02 03:04:05"}
    f.write_text(json.dumps(avant))
    (banc.missions / "a/notes.md").write_text("garde")
    banc.mission("cible", "10.0.0.9", "b")
    assert json.loads(f.read_text())["fin"]
    banc.mission("cible", "10.0.0.6", "a")
    assert json.loads(f.read_text()) == {"adresse": "10.0.0.6", "nom": "a", "debut": "2026-01-02 03:04:05", "fin": ""}
    assert (banc.missions / "a/notes.md").read_text() == "garde"


def test_sans_nom_prend_epreuve_du_mode_ctf(banc):
    assert banc.mission("cible", "10.0.0.5").returncode == 1
    (banc.barre / "mode").write_text("mode=ctf\ndossier=C:\\Users\\Moi\\Documents\\CTF\\crypto 2\ndebut=1\n")
    assert banc.mission("cible", "10.0.0.5").returncode == 0
    assert (banc.barre / "cible").read_text() == "10.0.0.5\tcrypto 2\n"


@pytest.mark.parametrize(
    "brut, propre",
    [
        ("\x1b[1;32mOK\x1b[0m\r\n", "OK\n"),
        ("10%\r50%\r100%\r\n", "100%\n"),
        ("abcdef\r\x1b[2Kxy\n", "xy\n"),
        ("abcdef\rxy\x1b[K\n", "xy\n"),
        ("abcdef\rxy\n", "xycdef\n"),
        ("abc\b\bX\n", "aXc\n"),
        ("\x1b]0;titre\x07a\x1b]8;;http://x\x1b\\b\n", "ab\n"),
        ("a\x00\x07b\u202ec\tz\n\n\n", "abc\tz\n"),
        ("x\x1b[999999999Cy\n", "x" + " " * 999 + "y\n"),
        ("", ""),
    ],
)
def test_nettoyer(brut, propre):
    assert m.nettoyer(brut) == propre


def test_preuve_garde_sortie_et_code(banc):
    banc.mission("cible", "127.0.0.1", "p")
    r = banc.mission("preuve", "test -t 1 && printf 'a\\rb\\033[31mc\\033[0m\\n'; exit 7")
    assert r.returncode == 7
    (f,) = (banc.missions / "p/preuves").iterdir()
    fiche, corps = m.lire_preuve(f)
    assert corps == "bc\n"
    assert fiche["Code de retour"] == "7" and fiche["Cible"] == "127.0.0.1"
    assert re.fullmatch(r"\d{4}-\d\d-\d\d \d\d:\d\d:\d\d", fiche["Date"])
    assert re.fullmatch(r"\d+,\d s", fiche["Durée"])


def test_preuve_garde_les_arguments_entiers(banc):
    banc.mission("cible", "127.0.0.1", "p")
    r = banc.mission("preuve", "printf", "%s|", "a b", "$(id)", "c;d", input="")
    assert r.returncode == 0
    (f,) = (banc.missions / "p/preuves").iterdir()
    assert m.lire_preuve(f)[1] == "a b|$(id)|c;d|\n"


def test_preuve_sans_mission_ne_lance_rien(banc, tmp_path):
    r = banc.mission("preuve", "touch", str(tmp_path / "trace"))
    assert r.returncode == 1 and "mission" in r.stderr
    assert not (tmp_path / "trace").exists()


def test_deux_preuves_dans_la_meme_seconde(banc):
    banc.mission("cible", "127.0.0.1", "p")
    for _ in range(3):
        banc.mission("preuve", "true")
    assert len(list((banc.missions / "p/preuves").iterdir())) == 3


def test_ports_nmap():
    assert m.ports_nmap(NMAP) == [
        ("boite.htb (10.0.0.5)", 22, "tcp", "ssh", "OpenSSH 9.6 | <b>x</b>"),
        ("boite.htb (10.0.0.5)", 80, "tcp", "http", ""),
    ]


@pytest.mark.parametrize(
    "t",
    ["<img src=x onerror=1>", "![a](http://x)", "[a](javascript:x)", "http://x.fr", "www.x.fr", "a|b\\|c", "`x`",
     "&lt;b&gt;", "a@b.fr", "# t", "- a", "1. a", "***", "a\n# b"],
)  # fmt: skip
def test_markdown_inerte(t):
    markdown = pytest.importorskip("markdown_it")
    h = markdown.MarkdownIt("commonmark").enable("table").render(m.md(t))
    assert re.fullmatch(r"<p>[^<>]*</p>\n", h), h
    ligne = markdown.MarkdownIt("commonmark").enable("table").render(f"| a | b |\n|---|---|\n| {m.md(t)} | fin |\n")
    assert ligne.count("<td>") == 2 and "<td>fin</td>" in ligne
    assert not re.search(r"(?<!\\)://|(?i:www)\.", m.md(t))


def mission_complete(banc):
    banc.mission("cible", "10.0.0.5", "r")
    d = banc.missions / "r"
    (d / "scans/a.nmap").write_text(NMAP)
    (d / "butin/drapeau.txt").write_text("flag")
    (d / "chall.zip").write_text("zip")
    (d / "captures/<i>.png").write_bytes(b"png")
    (d / "notes.md").write_text("# Accès\n<script>x</script>\n- point\n```\n# code\n```\n")
    (d / "journal.tsv").write_text(
        "2026-01-01 10:00:00\t0\t3\t/tmp\tcurl x | grep '<script>'\n"
        "ligne cassée\n"
        "2026-01-01 10:05:00\t1\t65\t/tmp\techo a\\nb\\\\n\n"
        "2026-01-01 10:06:00\t0\t1\t/tmp\th1c preuve 'a | b'\n"
        "2026-01-01 10:07:00\t0\t1\t/tmp\th1c preuve a && id\n"
    )
    banc.mission("preuve", "printf '%s\\n' '```' '</pre><script>y</script>'")
    return d


def test_rapport_complet_et_neutralise(banc):
    d = mission_complete(banc)
    r = banc.mission("rapport")
    assert r.returncode == 0, r.stderr
    t = (d / "rapport-r.md").read_text()
    hors_code = re.sub(r"(?ms)^(`{3,})texte\n.*?^\1$", "", t)
    assert not re.search(r"(?<!\\)<", hors_code)
    assert "````texte\n```\n" in t
    for h in ("flag", "zip"):
        assert hashlib.sha256(h.encode()).hexdigest() in t
    assert "OpenSSH 9.6" in t and "](captures/%3Ci%3E.png)" in t
    assert "h1c preuve 'a" not in t and "h1c preuve a" in t
    assert "ligne cassée" not in t and "1 min 5 s" in t
    assert t.index("10:00:00") < t.index("10:05:00")


def test_rapport_html_sans_balise_active(banc):
    d = mission_complete(banc)
    h = m.html_de("r", m.contenu(d, "r"))
    assert "<script" not in h and "&lt;script&gt;" in h
    assert "default-src 'none'" in h and 'src="captures/%3Ci%3E.png"' in h


def test_rapport_par_nom_apres_la_fin(banc):
    mission_complete(banc)
    banc.mission("cible", "fin")
    assert banc.mission("rapport").returncode == 1
    assert banc.mission("rapport", "r").returncode == 0
    assert banc.mission("rapport", "../r").returncode == 1
    assert banc.mission("rapport", "absente").returncode == 1


def zsh(banc, frappe):
    rc = BIN.parents[1] / ".config/h1c/mission.zsh"
    (banc.maison / ".zshrc").write_text(
        f"setopt HIST_IGNORE_SPACE HIST_IGNORE_DUPS\nHISTSIZE=99\nunsetopt PROMPT_SP zle\nPS1='PRET%# '\nsource {rc}\n"
    )
    (banc.maison / ".zshenv").write_text("")
    maitre, esclave = pty.openpty()
    env = {**banc.env, "PATH": f"{BIN}:/usr/bin:/bin", "TERM": "dumb"}
    p = subprocess.Popen(["zsh", "-i"], env=env, cwd=banc.maison, stdin=esclave, stdout=esclave, stderr=esclave)
    os.close(esclave)
    vu = ""
    for ligne in [*frappe.split("\n"), "exit"]:
        recu = ""
        while "PRET% " not in recu:
            assert select.select([maitre], [], [], 10)[0], vu + recu
            recu += os.read(maitre, 4096).decode()
        vu += recu
        os.write(maitre, ligne.encode() + b"\n")
    p.wait(10)
    os.close(maitre)
    return vu


def test_terminal_variables_et_journal(banc):
    vu = zsh(
        banc,
        "echo avant\nh1c-mission cible 10.0.0.5 z >/dev/null\necho :$CIBLE=$MISSION=\n echo cachee\nfalse\nfalse\n"
        "H1C_JOURNAL=non\necho muette\nH1C_JOURNAL=oui\nprint 'a\\\\b'\n"
        "h1c-mission cible fin >/dev/null\necho :${CIBLE-vide}=${MISSION-vide}=",
    )
    d = banc.missions / "z"
    assert f":10.0.0.5={d}=" in vu and ":vide=vide=" in vu
    lignes = [l.split("\t") for l in (d / "journal.tsv").read_text().splitlines()]
    assert [l[4] for l in lignes] == [
        "echo :$CIBLE=$MISSION=", "false", "false", "H1C_JOURNAL=non",
        "print 'a" + "\\" * 4 + "b'", "h1c-mission cible fin >/dev/null",
    ]  # fmt: skip
    assert [l[1] for l in lignes[1:3]] == ["1", "1"]


def test_terminal_suit_une_mission_changee_ailleurs(banc):
    banc.mission("cible", "10.0.0.5", "z")
    vu = zsh(banc, "H1C_UTILISATEUR='%s' h1c-mission cible 10.0.0.6 y >/dev/null; true\necho :$CIBLE=" % banc.windows)
    assert ":10.0.0.6=" in vu


@pytest.mark.parametrize("t", ["127.0.0.1", "2026-12-25 00:20:51", "3.5 s"])
def test_markdown_laisse_adresses_et_dates_lisibles(t):
    assert m.md(t) == t


def test_preuve_sans_sortie_le_dit(banc):
    banc.mission("cible", "127.0.0.1", "p")
    banc.mission("preuve", "true")
    blocs = m.contenu(banc.missions / "p", "p")
    assert ("texte", "Aucune sortie.") in blocs and ("code", "") not in blocs


def test_cellules_courtes_sur_une_seule_ligne():
    h = m.html_de("x", [("table", ("Port",), [("22/tcp",), ("v" * 90,)])])
    assert '<td class="court">22/tcp</td>' in h and "<td>" + "v" * 90 in h


def test_trouve_le_profil_windows(tmp_path):
    (tmp_path / "Zoe/AppData/Local/h1c").mkdir(parents=True)
    (tmp_path / "Autre").mkdir()
    assert m.profil(None, tmp_path) == tmp_path / "Zoe"
    assert m.profil("/ailleurs", tmp_path) == pathlib.Path("/ailleurs")
