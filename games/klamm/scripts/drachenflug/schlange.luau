-- Die weiße Schlange: Maße und Eigenschaften ihrer Art und die Arbeit ihrer Beine.
local rau = require("drachenflug/rauschen")
local sin = math.sin

-- Beine: angelegt im schnellen Flug, rudernd im langsamen, beim Bremsen und Greifen nach vorn
local function laufen(d, dt)
    local tempo = clamp((d.v - 14) / 26, 0, 1)
    for i, b in d.art.beine do
        local l = d.bein[i]
        local halt = math.max(if d.greifen then d.greifen else 0, d.bremst * 0.7)
        l.an = damp(l.an, tempo * (1 - halt), 2.2, dt)
        l.greif = damp(l.greif, halt, 4, dt)
        -- Der Ruderschlag kommt mit der Schubwelle an diesem Bein an
        local ph = d.phase
            - b[3] * d.art.laenge / d.art.wellentempo * 2 * math.pi * 0.4
            + (if i % 2 == 0 then 1.1 else 0)
        local rud = sin(ph) * (1 - l.an) * (0.4 + d.schlag)
        local nach = sin(ph - 0.9) * (1 - l.an) * (0.4 + d.schlag)
        local spaet = sin(ph - 1.7) * (1 - l.an) * (0.4 + d.schlag)
        local zit = rau(d, d.uhr * 3.1, i * 3) * 3 * (0.4 + tempo)
        local g, s, n = l.greif, b[2], b[1]
        local e = d.e
        e:turn(
            n .. "_0",
            s * (-6 * l.an + 14 * g),
            16 * l.an * -1 + rud * 22 + 20 * g + zit * 0.4,
            s * (18 * l.an - 10 * g)
        )
        e:turn(n .. "_1", 0, -8 * l.an + nach * 20 + 22 * g + zit, 0)
        e:turn(n .. "_2", 0, -22 * l.an + spaet * 26 - 24 * g + zit * 1.5, 0)
    end
end

-- Maße und Eigenschaften der weißen Schlange. Andere Arten übergeben eine eigene Tabelle (siehe lindwurm.luau).
return {
    laenge = 41.6,
    punkte = 38,
    kopf = "head",
    kiefer = "jaw",
    maul = 34,
    kopflang = 3.2,
    schlund = { 2.6, -0.72 },
    radius = 1.15,
    schub = 15,
    takt = { 0.32, 0.50 },
    welle = 2.5,
    wellentempo = 11,
    seite = 0.8,
    fest = { 7.0, 2.3 },
    daempf = { 0.62, 0.34 },
    trag = { 0.30, 0.62 },
    sack = 1.0,
    roll = { 5.2, 2.3 },
    bank = 1,
    beine = { { "leg_fl", -1, 0.17 }, { "leg_fr", 1, 0.17 }, { "leg_hl", -1, 0.55 }, { "leg_hr", 1, 0.55 } },
    stimme = 1,
    glieder = laufen,
}
