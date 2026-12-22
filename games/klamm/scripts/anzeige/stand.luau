-- Anzeige, gemeinsamer Stand: was gerade zu sehen ist und wie weit es eingeblendet ist.
-- boss_an, held_an = 0…1, zahl = gesammelter Schaden, sperre = nichts zeigen, wahl = Zeile im Menü, t = Uhr

local A = {
    boss_an = 0,
    held_an = 0,
    zahl = 0,
    zahl_t = 9,
    sperre = nil,
    melde = nil,
    wahl = 1,
    t = 0,
}

return A
