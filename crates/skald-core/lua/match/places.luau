-- Für `skald check`: Wo in den Partien dieser Szene jemand stehen können muss. Zu jeder Stelle, in welcher Datei sie
-- steht und als wievielte ihrer Liste. Ob dort Platz ist, prüft `skald_core::ai::Place`.
local P = {}
local SIZE = { zone = { 6, 3, 6 }, site = { 5, 3, 5 } }

local LISTS = { "spawn", "zone", "flag", "site", "loot" }
-- Eigene Plätze: Dann gehört die Partie auf eine andere Karte, auch wenn sie sonst auf einer von hier beruht
local function elsewhere(raw) return raw.spawn ~= nil or raw.ground ~= nil end

-- Die Partien dieser Szene: die laufende, die danach folgen, und was auf einer davon beruht
local function here()
    local g = require("skald/match").now
    local all, known = {}, {}
    local function add(n)
        if type(n) == "string" and not known[n] and table.find(folder("matches"), n) then
            known[n] = true
            table.insert(all, n)
        end
    end
    if not g then return all end
    add(g.cfg.name)
    for _, n in g.turns or {} do
        add(n)
    end
    for _, n in folder("matches") do
        local raw = data(`matches/{n}`)
        if known[raw.like] and not elsewhere(raw) then add(n) end
    end
    return all
end

function P.all()
    local out, done = {}, {}
    for _, n in here() do
        local raw = data(`matches/{n}`)
        local base = if raw.like then data(`matches/{raw.like}`) else {}
        for _, list in LISTS do
            -- Was hier fehlt, steht in der Partie, auf der sie beruht
            local from, name = raw, n
            if raw[list] == nil then
                from, name = base, raw.like
            end
            local key = `{name} {list}`
            if from[list] == nil or done[key] then continue end
            done[key] = true
            local ground = raw.ground
            if ground == nil then ground = base.ground end
            for i, x in from[list] do
                local p = x.pos or { 0, 0, 0 }
                -- Weit verstreute Beute sucht sich selbst Stellen, zu denen man kommt
                local wide = list == "loot" and (x.radius or 0) > 8
                table.insert(out, {
                    file = `matches/{name}.toml`, list = list, nr = i, radius = if wide then 0 else x.radius or 0,
                    size = x.size or SIZE[list] or { 0, 0, 0 }, ground = ground or false,
                    pos = { p[1], p[2] + (if ground then world:ground(p[1], p[3]) else 0), p[3] },
                })
            end
        end
    end
    return out
end

return P
