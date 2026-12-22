-- Anzeige, Tasten: Buchstabe oder Wort im Kästchen, für Tastatur und Maus oder für das Gamepad.
local A = require("anzeige/stand")
local S = require("anzeige/stil")
local HELL, GOLD = S.HELL, S.GOLD
local f, text = S.farbe, S.text

-- { Tastatur und Maus, Gamepad }
A.TASTE = {
    attack = { "Maus L", "X" },
    heavy = { "Maus R", "Y" },
    dodge = { "Leer", "B" },
    jump = { "Strg", "A" },
    block = { "F", "LB" },
    heal = { "R", "Kreuz oben" },
    lock = { "Q", "R3" },
    use = { "E", "LB + Y" },
    sprint = { "Umschalt", "LT" },
    skip = { "Leer", "A" },
    pause = { "Esc", "Start" },
    enter = { "Enter", "A" },
}

function A.taste(x, y, k, a)
    local t = A.TASTE[k]
    local s = if input.pad then t[2] else t[1]
    local w = math.max(ui:measure(s, 17, 0.5) + 20, 30)
    ui:rect(x, y - 21, w, 30, { 0.02, 0.025, 0.025, 0.72 * a }, 5)
    ui:rect(x, y + 7, w, 2, f(GOLD, 0.65 * a), 1)
    text(x + w / 2, y, s, 17, HELL, a, { s = 0.5 })
    return w
end

return A
