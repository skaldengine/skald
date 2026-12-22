-- szene: winterwacht
-- zeit: 420
-- Spielt die Geschichte einmal durch: aufstehen, zum Altar laufen, Schwert ziehen, Boss besiegen.
local combat = require("skald/combat")
local t, gefallen = 0, false

local function hin(p)
    -- Eingabe ist relativ zur Kamera
    local held = world:find("held")
    local d = flat(p - held.pos)
    if vector.magnitude(d) < 0.1 then return 0, 0 end
    d = vector.normalize(d)
    local f = vector.normalize(flat(cam.target - cam.pos))
    return d.x * -f.z + d.z * f.x, d.x * f.x + d.z * f.z
end

local WEG = { v3(1.3, 0, 24), v3(0.3, 0, 13), v3(0, 0, 1.45) }
local i = 1
return function(dt)
    t += dt
    local held, boss = world:find("held"), world:find("boss")
    if store.gewonnen then pass("Boss besiegt nach " .. math.floor(t) .. " s, " .. (store.bot_tode or 0) .. " Tode") end
    if store.checkpoint ~= "arena" then
        local p = WEG[i]
        if dist(held.pos, p) < (if i == 3 then 0.35 else 1.2) and i < 3 then
            i += 1
        end
        local x, y = hin(WEG[i])
        -- Erst nach dem Aufstehen lässt sich der Held bewegen, vorher Titel und Szenen wegdrücken
        return { x = x, y = y, sprint = dist(held.pos, WEG[3]) > 6, use = math.floor(t * 2) % 2 == 0, skip = true }
    end
    if held.clip == "tod" then
        -- Beim Neustart wird auch dieses Skript neu geladen, gezählt wird deshalb im Spielstand
        if not gefallen then
            gefallen = true
            store.bot_tode = (store.bot_tode or 0) + 1
        end
        if store.bot_tode > 3 then fail("Held stirbt zu oft") end
        return {}
    end
    local d = dist(held.pos, boss.pos)
    local x, y = hin(boss.pos)
    local c, ct = boss.clip, boss.clip_time
    -- Ausweichen kurz bevor der Hieb landet
    local gefahr =
        { sensen = { 0.80, 1.15 }, rueckhand = { 0.32, 0.60 }, spalter = { 1.02, 1.30 }, stoss = { 0.78, 1.08 } }
    local g = gefahr[c]
    if g and ct > g[1] and ct < g[2] and d < 7 then return { x = 1, y = 0.3, dodge = math.floor(t * 20) % 2 == 0 } end
    if c == "eiswelle" and ct > 1.4 and ct < 2.9 then
        return { x = 0, y = -1, sprint = true, dodge = math.floor(t * 3) % 2 == 0 }
    end
    local f = combat.of(held)
    if f and f.hp < 45 and not g and c ~= "eiswelle" then
        return { x = -x, y = -y, heal = math.floor(t * 4) % 2 == 0 }
    end
    if d > 2.9 then return { x = x, y = y } end
    if g and ct < g[1] then return { x = 0.6, y = 0 } end
    return { attack = math.floor(t * 8) % 2 == 0 }
end
