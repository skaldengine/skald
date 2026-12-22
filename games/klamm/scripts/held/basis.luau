-- Held, gemeinsame Grundlage aller Teile: Zahlen aus werte/held.toml und was jeder Zustand zulässt.
local B = { WERTE = data("werte/held") }

-- Was jeder Zustand zulässt, sobald das Zeichen "weg" gefallen ist. Nach "frei" geht alles.
B.REGELN = {
    hieb = { dodge = true, block = true, jump = true },
    schwer = { dodge = true, block = true },
    laden = { dodge = true, immer = true },
    schritt = { attack = true, heavy = true, jump = true, block = true, heal = true },
    rolle = { attack = true, heavy = true, block = true, dodge = true },
    parade = { attack = true, heavy = true, dodge = true, block = true },
    blocktreffer = { attack = true, dodge = true, block = true },
    treffer = { dodge = true, block = true },
    heilen = { dodge = true, block = true, attack = true },
    landen = { attack = true, dodge = true, block = true, heavy = true },
    geist = { dodge = true, block = true },
    aufstehen = { dodge = true, block = true, attack = true },
    bruch = { dodge = true },
}

return B
