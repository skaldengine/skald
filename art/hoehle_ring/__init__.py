"""Bronzedrache und Siegel im Arenaboden: gezeichnet als Relief, gebacken zu zwei Textursätzen (hoehle_ring 8192×1024
rund um den Kreis, hoehle_siegel 1024²). s = Weg am Kreis mit Halbmesser 12.25 m, y = Abstand davon nach außen.
Kopf bei s 0…7, Schwanz läuft auf ihn zu"""

from .zeichnung import R0, R1, RM, SR, Tafel, UM, kurve
from .drache import bein, breite, kopf, leib, mitte
from .ring import rahmen, ringbild, wolke
from .siegel import siegelbild
from .stoffe import bronze, kratzer, lin, normalen, puetz, srgb, steinboden
from .baecker import TEX, backe, backen
from .netzrelief import relief
