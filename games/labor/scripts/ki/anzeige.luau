-- Anzeige: wer hat wie viel gemerkt, eigenes Leben, was zu tun ist
local ai = require("skald/ai")
local spieler = require("ki/spieler")
local M = { hint = "", text = "", shown = 0 }

function M.say(t)
    M.text, M.shown = t, 4
end

local FARBE = {
    suspicious = { 1.0, 0.82, 0.35 },
    searching = { 1.0, 0.55, 0.2 },
    combat = { 1.0, 0.22, 0.12 },
}
function M.draw()
    for _, me in ai.list do
        local c = FARBE[me.level]
        if c and me.e.alive and not me.gone then
            local head = me.e.pos + v3(0, 2.25, 0)
            local x, y, visible = ui:project(head)
            local d = dist(head, cam.pos)
            if visible and d < 45 then
                local a = clamp((45 - d) / 15, 0, 1)
                local aware = if me.level == "suspicious" and me.foe then me.foe.aware else 1
                local w = 34
                ui:rect(x - w / 2, y, w, 4, { color = { 0, 0, 0, 0.55 * a } })
                ui:rect(x - w / 2, y, w * aware, 4, { color = { c[1], c[2], c[3], a } })
                if me.level ~= "suspicious" then
                    ui:text(x, y - 26, if me.level == "combat" then "!" else "?", {
                        size = 26,
                        align = 0.5,
                        color = { c[1], c[2], c[3], a },
                        shadow = 0.8,
                    })
                end
            end
        end
    end
    local f = spieler.f
    if f and f.hp < f.max_hp then
        ui:rect(60, 1010, 320, 7, { color = { 0, 0, 0, 0.5 } })
        ui:rect(60, 1010, 320 * f.shown / f.max_hp, 7, { color = { 0.9, 0.75, 0.6, 0.6 } })
        ui:rect(60, 1010, 320 * f.hp / f.max_hp, 7, { color = { 0.75, 0.12, 0.08, 1 } })
    end
    if M.hint ~= "" then ui:text(ui.width / 2, 900, M.hint, { size = 24, align = 0.5, shadow = 0.8 }) end
    M.shown = math.max(0, M.shown - time.dt)
    if M.shown > 0 then
        ui:text(ui.width / 2, 180, M.text, {
            size = 34,
            align = 0.5,
            color = { 0.92, 0.95, 1, math.min(1, M.shown) },
            shadow = 0.8,
        })
    end
end

return M
