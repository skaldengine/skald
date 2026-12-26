local S = require("fight/stand")
local M = { line = "", till = 0, hint = "" }

function M.saga(t, s)
    M.line, M.till = t, time.now + (s or 3.5)
end

local function beam(x, y, w, f, colour)
    ui:rect(x, y, w, 8, { 0, 0, 0, 0.55 }, 2)
    ui:rect(x, y, w * f.shown / f.max_hp, 8, { 0.95, 0.80, 0.62, 0.65 }, 2)
    ui:rect(x, y, w * f.hp / f.max_hp, 8, colour, 2)
    ui:rect(x, y + 12, w * math.max(f.poise, 0) / f.max_poise, 3, { 0.75, 0.86, 1, 0.7 }, 1)
end

function M.draw(hero, watchman)
    local middle = ui.width / 2
    if S.place == "fight" then
        beam(60, 1000, 340, hero.f, { 0.72, 0.12, 0.08, 1 })
        for i = 1, hero.potions do
            ui:ring(60 + i * 26 - 14, 974, 8, 3, 1, { 0.45, 0.95, 0.60, 0.95 })
        end
        ui:text(middle, 76, "Guard of the Circle", { size = 24, align = 0.5, shadow = 0.8 })
        beam(middle - 330, 92, 660, watchman.f, { 0.62, 0.10, 0.10, 1 })
    end
    if M.hint ~= "" then ui:text(middle, 900, M.hint, { size = 26, align = 0.5, shadow = 0.8 }) end
    local rest = M.till - time.now
    if rest > 0 then
        local colour = { 1, 0.96, 0.9, math.min(rest * 2, 1) }
        ui:text(middle, 840, M.line, { size = 26, align = 0.5, shadow = 0.8, color = colour })
    end
end

return M
