-- Leben, Haltung und was zu tun ist
local S = require("kampf/stand")
local M = { zeile = "", bis = 0, hinweis = "" }

function M.sage(t, s)
    M.zeile, M.bis = t, time.now + (s or 3.5)
end

local function balken(x, y, w, f, farbe)
    ui:rect(x, y, w, 8, { 0, 0, 0, 0.55 }, 2)
    ui:rect(x, y, w * f.shown / f.max_hp, 8, { 0.95, 0.80, 0.62, 0.65 }, 2)
    ui:rect(x, y, w * f.hp / f.max_hp, 8, farbe, 2)
    -- Haltung: ist sie leer, taumelt er
    ui:rect(x, y + 12, w * math.max(f.poise, 0) / f.max_poise, 3, { 0.75, 0.86, 1, 0.7 }, 1)
end

function M.draw(held, waechter)
    local mitte = ui.width / 2
    if S.ort == "kampf" then
        balken(60, 1000, 340, held.f, { 0.72, 0.12, 0.08, 1 })
        for i = 1, held.traenke do
            ui:ring(60 + i * 26 - 14, 974, 8, 3, 1, { 0.45, 0.95, 0.60, 0.95 })
        end
        ui:text(mitte, 76, "Guard of the Circle", { size = 24, align = 0.5, shadow = 0.8 })
        balken(mitte - 330, 92, 660, waechter.f, { 0.62, 0.10, 0.10, 1 })
    end
    if M.hinweis ~= "" then ui:text(mitte, 900, M.hinweis, { size = 26, align = 0.5, shadow = 0.8 }) end
    local rest = M.bis - time.now
    if rest > 0 then
        local farbe = { 1, 0.96, 0.9, math.min(rest * 2, 1) }
        ui:text(mitte, 840, M.zeile, { size = 26, align = 0.5, shadow = 0.8, color = farbe })
    end
end

return M
