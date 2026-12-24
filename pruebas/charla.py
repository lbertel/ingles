#!/usr/bin/env python3
"""Mide la espera en una charla de cuatro turnos.
Uso: charla.py local [puerto] | charla.py agy [modelo]"""
import json, subprocess, sys, tempfile, time, urllib.request
SIS = ("You are a friendly American job interviewer talking with an A2 English learner. Do not use "
       "tools. Reply in at most 2 short simple sentences and end with a question. ")
TURNOS = ["Hello, I am ready for the interview.", "I work with computers since five years.",
          "Yesterday I have fixed a big problem in my work.", "The server was down and I restarted it."]

def local(puerto):
    hist = [{"role": "system", "content": SIS}]
    for t in TURNOS:
        hist.append({"role": "user", "content": t})
        d = json.dumps({"messages": hist, "stream": True, "max_tokens": 120,
                        "chat_template_kwargs": {"enable_thinking": False}}).encode()
        r = urllib.request.Request(f"http://127.0.0.1:{puerto}/v1/chat/completions", d,
                                   {"Content-Type": "application/json"})
        s = time.time(); uno = frase = None; txt = ""; n = 0
        for l in urllib.request.urlopen(r, timeout=60):
            if not l.startswith(b"data: {"): continue
            ch = json.loads(l[6:]).get("choices") or []
            c = ch[0]["delta"].get("content") if ch else None
            if c:
                n += 1; txt += c; uno = uno or time.time() - s
                if frase is None and any(x in txt for x in ".!?"): frase = time.time() - s
        hist.append({"role": "assistant", "content": txt})
        f = time.time() - s
        print(f"1er texto {uno or 0:.2f} s | 1a frase {frase or 0:.2f} s | fin {f:.2f} s | {n/f:.1f} tokens/s | {txt!r}", flush=True)

def agy(modelo):
    with tempfile.TemporaryDirectory() as t0:
        p = subprocess.Popen(["agy", "--model", modelo, "--input-format", "stream-json", "--output-format",
                              "stream-json"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, cwd=t0)
        for i, t in enumerate(TURNOS):
            s = time.time(); uno = None
            p.stdin.write(json.dumps({"event": "user", "message": {"content": (SIS if i == 0 else "") + t}}) + "\n")
            p.stdin.flush()
            for l in p.stdout:
                o = json.loads(l)
                if (o.get("step_update") or {}).get("text_delta"): uno = uno or time.time() - s
                if o.get("event") == "result":
                    print(f"1er texto {uno or 0:.2f} s | fin {time.time()-s:.2f} s | {o['result'].get('response','')!r}", flush=True)
                    break
        p.stdin.close(); p.wait(10)

quien = sys.argv[1]
if quien == "local": local(sys.argv[2] if len(sys.argv) > 2 else "8089")
else: agy(sys.argv[2] if len(sys.argv) > 2 else "claude-sonnet-5-5-low")
