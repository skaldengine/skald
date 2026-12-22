-- Anzeige, Menüs: Titel und Pause mit der Liste der Tasten.
local A = require("anzeige/stand")
local S = require("anzeige/stil")
local HELL, GOLD, MATT = S.HELL, S.GOLD, S.MATT
local f, text = S.farbe, S.text

local STEUERUNG = {
    { "attack", "Schlag" },
    { "heavy", "Schwerer Schlag, halten lädt" },
    { "dodge", "Ausweichen, zweimal rollt" },
    { "block", "Blocken, im letzten Moment parieren" },
    { "jump", "Springen" },
    { "heal", "Trinken" },
    { "use", "Geisterschlag, wenn der Fokus reicht" },
    { "lock", "Gegner erfassen" },
    { "sprint", "Rennen" },
}

local function wahl(liste, x, y, a, al)
    if input:pressed("down") then
        A.wahl = A.wahl % #liste + 1
        audio:play("ui_auswahl", { vol = 0.6 })
    elseif input:pressed("up") then
        A.wahl = (A.wahl - 2) % #liste + 1
        audio:play("ui_auswahl", { vol = 0.6 })
    end
    for i, s in liste do
        local an = i == A.wahl
        local w = ui:measure(s, 28, 2)
        if an then
            ui:gradient(
                x - (if al == 0 then 40 else w / 2 + 60),
                y + (i - 1) * 58 - 34,
                w + 120,
                46,
                { 0.86, 0.72, 0.46, 0.20 * a },
                { 0.86, 0.72, 0.46, 0 },
                false
            )
        end
        text(x, y + (i - 1) * 58, s, 28, if an then HELL else MATT, a, { a = al or 0.5, s = 2 })
    end
    if input:pressed("use") or input:pressed("jump") or input:pressed("attack") then
        input:consume("use")
        input:consume("jump")
        input:consume("attack")
        audio:play("ui_auswahl", { vol = 0.8 })
        return A.wahl
    end
    return nil
end

function A.draw_titel(name, unter, liste, a)
    ui:gradient(0, 0, ui.width * 0.66, 1080, { 0, 0, 0, 0.86 * a }, { 0, 0, 0, 0 }, false)
    text(150, 430, name, 128, HELL, a, { a = 0, s = 14, schatten = 0.2 })
    ui:rect(154, 462, 560, 2, f(GOLD, 0.75 * a))
    text(155, 508, unter, 26, { 0.98, 0.86, 0.62 }, a, { a = 0, s = 3.5, schatten = 1 })
    return if a > 0.9 then wahl(liste, 155, 660, a, 0) else nil
end

function A.draw_pause(liste)
    ui:rect(0, 0, ui.width, 1080, { 0.005, 0.01, 0.01, 0.80 })
    text(ui.width * 0.27, 300, "Pause", 66, HELL, 1, { a = 0.5, s = 8 })
    ui:rect(ui.width * 0.27 - 120, 330, 240, 2, f(GOLD, 0.7))
    for i, s in STEUERUNG do
        local y = 318 + (i - 1) * 56
        local x = ui.width * 0.52
        A.taste(x, y, s[1], 0.95)
        text(x + 150, y, s[2], 21, MATT, 1, { a = 0, s = 0.6 })
    end
    return wahl(liste, ui.width * 0.27, 470, 1, 0.5)
end

return A
