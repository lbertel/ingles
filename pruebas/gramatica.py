#!/usr/bin/env python3
"""Compara correcciones. Uso: gramatica.py local [puerto] | gramatica.py agy [modelo]
Las frases con null ya son correctas: tocarlas cuenta como falso error."""
import json, re, subprocess, sys, tempfile, time, urllib.request
from pathlib import Path

AQUI = Path(__file__).parent
INSTR = ("You correct sentences from a Spanish-speaking English learner. Do not use tools. "
         "Fix only real grammar mistakes with minimal changes. If the sentence is already correct, "
         "return it unchanged. Answer with one corrected sentence per line, same order, no numbers, "
         "no comments.\n\n")

def norm(s):
    s = s.lower().replace("’", "'")
    for a, b in (("i've", "i have"), ("i'm", "i am"), ("it's", "it is"), ("doesn't", "does not"),
                 ("didn't", "did not")):
        s = s.replace(a, b)
    return re.sub(r"[^a-z0-9 ]", "", s).split()

def local(txt, puerto):
    d = json.dumps({"messages": [{"role": "user", "content": INSTR + txt}], "temperature": 0,
                    "max_tokens": 600, "chat_template_kwargs": {"enable_thinking": False}}).encode()
    r = urllib.request.Request(f"http://127.0.0.1:{puerto}/v1/chat/completions", d,
                               {"Content-Type": "application/json"})
    return json.load(urllib.request.urlopen(r, timeout=120))["choices"][0]["message"]["content"]

def agy(txt, modelo):
    with tempfile.TemporaryDirectory() as t:
        r = subprocess.run(["agy", "--model", modelo, "-p", INSTR + txt],
                           capture_output=True, text=True, timeout=120, cwd=t)
    if r.returncode:
        sys.exit(r.stderr)
    return r.stdout

quien = sys.argv[1]
arg = sys.argv[2] if len(sys.argv) > 2 else {"local": "8089", "agy": "claude-sonnet-5-5-low"}[quien]
frases = json.loads((AQUI / "frases.json").read_text())
t = time.time()
sal = {"local": local, "agy": agy}[quien]("\n".join(f for f, _ in frases), arg)
seg = time.time() - t
lin = [l.strip() for l in sal.splitlines() if l.strip()]
if len(lin) != len(frases):
    sys.exit(f"Esperaba {len(frases)} líneas y llegaron {len(lin)}:\n{sal}")
bien = falsos = 0
for (mal, ok), r in zip(frases, lin):
    esperado = ok or mal
    acierto = norm(r) == norm(esperado)
    if ok: bien += acierto
    else: falsos += not acierto
    if not acierto: print(f"REVISAR  {mal}\n   esperado: {esperado}\n   obtenido: {r}")
n = sum(1 for _, ok in frases if ok)
print(f"{quien} {arg}: {bien}/{n} errores corregidos como se esperaba; {falsos}/{len(frases)-n} frases correctas alteradas; {seg:.1f} s")
print("Las líneas REVISAR pueden ser alternativas válidas: leerlas a mano.")
