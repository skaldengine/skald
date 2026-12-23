"""Bewegungen backen: aus wenigen Schlüsselposen (art/posen/<figur>.toml) wird anims/<figur>.toml.
Die Engine hält an jedem Schlüssel an. Hier laufen alle Werte auf glatten Kurven durch die Posen, die Hüfte geht
voraus, Klinge und Hände kommen nach, Füße bleiben in der Welt stehen und setzen mit einem Schritt um, das Gewicht
wandert auf das Standbein, Einschläge federn nach. Die zweite Hand gleitet am Schaft dorthin, wo der Arm hinreicht.
Danach dünnt ein Filter die Schlüssel wieder aus.
  python art/bewegung.py held|orun                 backen (immer die ganze Datei) und prüfen
  python art/bewegung.py held bild hieb1 hieb2 … [-n 12]
      Bogen: jede Bewegung von schräg vorn und von der Seite, nach cache/bogen/
Posen-Schlüssel wie in docs/en/animation.md, dazu:
  p = "name"   Pose aus [_posen] übernehmen
  yaw = Grad   ganzen Körper drehen (Hände, Klinge, Füße mit)
  hoch = m     ganzen Körper heben
  zwei = 0..1  linke Hand am Schaft, Abstand `griff`
  v = Tempo    durch den Schlüssel (1 = glatt, 0 = Halt)
  stoss = Kraft Nachfedern nach einem Einschlag
Clip-Schlüssel: base (Pose), loop, upper, mask (wie in der Engine), event, lag (Nachlauf), leben (Zittern),
frei = true (Füße nicht verankern), griff"""

import sys

from bewegung import alles, bogen

if __name__ == "__main__":
    a = sys.argv[1:]
    fig = a[0]
    if len(a) > 1 and a[1] == "bild":
        n = 12
        r = a[2:]
        if "-n" in r:
            k = r.index("-n")
            n = int(r[k + 1])
            r = r[:k] + r[k + 2 :]
        bogen(fig, r, n)
    else:
        print("\n".join(alles(fig)) or "keine Auffälligkeiten")
