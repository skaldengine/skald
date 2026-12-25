-- Punkte, Namen, Leben, Leitung und die Bahn des nächsten Fasses
local net = require("skald/net")
local gehen = require("netz/gehen")
local M = { text = "", shown = 0, color = nil, big = false }

M.COLOR = { blue = { 0.45, 0.66, 1.0 }, green = { 0.62, 0.92, 0.42 } }
local function tone(team, a)
    local c = M.COLOR[team] or { 1, 1, 1 }
    return { c[1], c[2], c[3], a or 1 }
end
function M.say(t, team, big)
    -- Wer gewonnen hat, bleibt stehen, auch wenn noch Fässer fallen
    if M.big and M.shown > 0 and not big then return end
    M.text, M.shown, M.color, M.big = t, if big then 5 else 3.5, team, big == true
end

local function names(me)
    for _, p in net.players do
        local e = p.figure
        if e and e ~= me then
            local x, y, visible = ui:project(e.pos + UP * (if e.net.down then 0.9 else 2.05))
            local d = dist(e.pos, cam.pos)
            if visible and d < 40 then
                local a = clamp((40 - d) / 12, 0, 1) * (if p.here then 1 else 0.35)
                ui:text(x, y - 8, p.name, { size = 19, align = 0.5, color = tone(e.net.team, a), shadow = 1 })
                if e.net.health < 100 then
                    ui:rect(x - 26, y, 52, 4, { 0, 0, 0, 0.55 * a }, 2)
                    ui:rect(x - 26, y, 52 * e.net.health / 100, 4, tone(e.net.team, a), 2)
                end
            end
        end
    end
end
-- Punkte auf der Bahn, je weiter weg, desto blasser
local function curve(e)
    local p, v = gehen.hand(e), gehen.aim(vector.normalize(cam.target - cam.pos)) * gehen.SPEED
    for i = 1, 26 do
        -- Die Luft bremst wie in gehen.pitch
        p, v = p + v * 0.075, v * (1 - 0.15 * 0.075) - UP * 9.81 * 0.075
        if p.y < 0.1 then break end
        local x, y, visible = ui:project(p)
        if visible then
            local r = 7 - i * 0.14
            ui:ring(x, y, r + 1.5, r + 1.5, 1, { 0, 0, 0, 0.35 })
            ui:ring(x, y, r, r, 1, { 1, 0.93, 0.8, 0.95 - i * 0.02 })
        end
    end
end

function M.draw(dt, debug)
    local me = net.me and net.me.figure
    local mid = ui.width / 2
    ui:rect(mid - 130, 34, 260, 66, { 0.03, 0.035, 0.05, 0.5 }, 10)
    ui:text(mid - 66, 82, tostring(net.state.netz_blue), { size = 44, align = 0.5, color = tone("blue") })
    ui:text(mid + 66, 82, tostring(net.state.netz_green), { size = 44, align = 0.5, color = tone("green") })
    ui:text(mid, 80, "·", { size = 40, align = 0.5, color = { 1, 1, 1, 0.5 } })
    names(me)
    if me then
        if not me.net.down and me.net.cooldown == 0 then curve(me) end
        ui:rect(60, 1010, 300, 8, { 0, 0, 0, 0.5 }, 4)
        ui:rect(60, 1010, 300 * me.net.health / 100, 8, tone(me.net.team), 4)
        if dist(flat(me.pos), v3()) < 5 then
            local t = if net.state.netz_open then "E  Close the gate" else "E  Open the gate"
            ui:text(mid, 940, t, { size = 24, align = 0.5, shadow = 0.8 })
        end
    end
    if net.online then
        local s = net.stats()
        local t = `{math.round(s.ping or 0)} ms`
        ui:text(ui.width - 60, 1018, t, { size = 18, align = 1, color = { 1, 1, 1, 0.6 }, shadow = 0.8 })
    end
    M.shown = math.max(0, M.shown - dt)
    if M.shown > 0 then
        ui:text(mid, 190, M.text, {
            size = if M.big then 64 else 34,
            align = 0.5,
            color = tone(M.color, math.min(1, M.shown)),
            shadow = 1,
        })
    end
end

return M
