-- Anzeige, Tasten: Buchstabe oder Wort im Kästchen, für Tastatur und Maus oder für das Gamepad.
local A = require("anzeige/stand")
local S = require("anzeige/stil")
local HELL, GOLD = S.HELL, S.GOLD
local f, text = S.farbe, S.text

-- Beim Gehen sind es vier Tasten, sonst steht da, womit die Tat wirklich belegt ist
local function wort(k)
    if k == "gehen" then return tr(if input.pad then "taste.stick" else "taste.wasd") end
    return ui:key(k)
end

function A.taste(x, y, k, a)
    local s = wort(k)
    local w = math.max(ui:measure(s, 17, 0.5) + 20, 30)
    ui:rect(x, y - 21, w, 30, { 0.02, 0.025, 0.025, 0.72 * a }, 5)
    ui:rect(x, y + 7, w, 2, f(GOLD, 0.65 * a), 1)
    text(x + w / 2, y, s, 17, HELL, a, { s = 0.5 })
    return w
end

return A
