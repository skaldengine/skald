-- Partien lesen: `matches/<name>.toml` mit Vorgaben, geprüft.
local fill = require("skald/arms/desc").fill
local items = require("skald/match/items")
local D = {}

local HEAD = {
    title = "", mode = "deathmatch", size = 4, score = -1, time = 300, rounds = 1, swap = 0, warmup = 10, freeze = 3,
    pause = 6, ending = -1,
    respawn = 4, shield = 2, overtime = true, death_cam = true, attack = "", zone_mode = "all", turn = 60,
    take = 2.5, recall = 18, ground = false, hidden = true, see = 0,
    loadouts = {}, teams = {}, spawn = {}, zone = {}, flag = {}, site = {}, ring = {},
    items = {}, loot = {},
}
local PARTS = {
    player = { character = "", stats = {} },
    bounds = { area = {}, seconds = 8, damage = 30 },
    hear = { shot = 4, step = 18, ability = 60, ride = 70 },
    bag = items.BAG,
    bomb = { plant = 3, defuse = 5, fuse = 40, radius = 18, damage = 400, model = "" },
}
local TEAM = { name = "", title = "", color = { 1, 1, 1 }, character = "", paint = {} }
local PLACE = {
    spawn = { team = "", pos = { 0, 0, 0 }, yaw = 0, radius = 0, zone = "" },
    zone = { name = "A", pos = { 0, 0, 0 }, size = { 6, 3, 6 } },
    flag = { team = "", pos = { 0, 0, 0 }, model = "", paint = {} },
    site = { name = "A", pos = { 0, 0, 0 }, size = { 5, 3, 5 } },
    loot = items.PLACE,
}
-- Ohne Angabe: so viele Punkte gewinnen
D.score = { deathmatch = 30, elimination = 0, zone = 100, flag = 3, bomb = 0, survivor = 0 }

-- `like`: alles von einer anderen Partie, was hier nicht selbst steht
local function whole(name, raw, bad)
    if raw.like == nil then return raw end
    local all = data(`matches/{raw.like}`)
    if all.like ~= nil then bad(`matches/{name}.toml: like = "{raw.like}" stands on another match itself`) end
    all = table.clone(all)
    for k, v in raw do
        all[k] = v
    end
    all.like = nil
    return all
end
function D.make(name, raw, bad)
    raw = whole(name, raw, bad)
    local at = `matches/{name}.toml`
    local modes = require("skald/match/modes")
    local head = {}
    for k, v in raw do
        if not PARTS[k] then head[k] = v end
    end
    local c = fill(head, HEAD, at, bad)
    c.name = name
    if c.title == "" then c.title = name end
    for k, d in PARTS do
        c[k] = fill(raw[k] or {}, d, `{at}: [{k}]`, bad)
    end
    if raw.teams == nil then
        c.teams = {
            { name = "red", title = "Red", color = { 0.95, 0.30, 0.22 } },
            { name = "blue", title = "Blue", color = { 0.25, 0.55, 1.0 } },
        }
    end
    for i, t in c.teams do
        c.teams[i] = fill(t, TEAM, `{at}: team {i}`, bad)
        if c.teams[i].title == "" then c.teams[i].title = c.teams[i].name end
        if c.teams[i].character == "" then c.teams[i].character = nil end
    end
    for k, d in PLACE do
        for i, x in c[k] do
            local y = fill(x, d, `{at}: [[{k}]] {i}`, bad)
            y.pos = v3(table.unpack(y.pos))
            if y.size then y.size = v3(table.unpack(y.size)) end
            c[k][i] = y
        end
    end
    require("skald/match/bounds").check(c, at, bad, PLACE)
    local ring = require("skald/match/ring")
    for i, x in c.ring do
        c.ring[i] = fill(x, ring.KEYS, `{at}: [[ring]] {i}`, bad)
    end
    ring.check(c, at, bad)
    items.check(c, at, bad)
    if not modes[c.mode] or type(modes[c.mode]) ~= "table" then
        local all = {}
        for n, m in modes do
            if type(m) == "table" then table.insert(all, n) end
        end
        table.sort(all)
        bad(`{at}: mode = "{c.mode}" does not exist. Allowed: {table.concat(all, ", ")}`)
        c.mode = "deathmatch"
    end
    if c.score < 0 then c.score = D.score[c.mode] or 0 end
    local need = modes[c.mode].needs
    if need and #c[need] == 0 then bad(`{at}: mode = "{c.mode}" needs at least one [[{need}]]`) end
    if c.see ~= 0 and c.see < 5 then
        bad(`{at}: see = {c.see}: at least 5 m, or 0 for as far as the view reaches`)
        c.see = 0
    end
    if modes[c.mode].once then c.respawn = -1 end
    if c.mode == "bomb" and c.attack == "" and c.teams[1] then c.attack = c.teams[1].name end
    if #c.spawn == 0 then bad(`{at}: needs at least one [[spawn]]`) end
    for i, x in c.spawn do
        local known = x.zone == ""
        for _, z in c.zone do
            known = known or z.name == x.zone
        end
        if not known then bad(`{at}: [[spawn]] {i}: there is no [[zone]] with the name "{x.zone}"`) end
    end
    for n, l in c.loadouts do
        local function each(list, what, load)
            for _, x in list or {} do
                local ok, e = pcall(load, x)
                if not ok then bad(`{at}: loadouts.{n}: {what} "{x}" is missing or wrong: {e}`) end
            end
        end
        each(l.weapons, "weapon", require("skald/arms").load)
        each(l.abilities, "ability", require("skald/ability").load)
    end
    return c
end
-- `ground`: Höhen in der Datei zählen vom Gelände aus. Erst in der Szene steht fest, wie hoch das ist
function D.settle(c)
    if not c.ground then return c end
    for k in PLACE do
        for _, x in c[k] do
            x.pos += UP * world:ground(x.pos.x, x.pos.z)
        end
    end
    c.ground = false
    return c
end
function D.load(name)
    local wrong = {}
    local c = D.make(name, data(`matches/{name}`), function(t) table.insert(wrong, t) end)
    if #wrong > 0 then error(table.concat(wrong, "\n"), 0) end
    return c
end
function D.check()
    local wrong = {}
    for _, n in folder("matches") do
        local ok, e = pcall(function() D.make(n, data(`matches/{n}`), function(t) table.insert(wrong, t) end) end)
        if not ok then table.insert(wrong, tostring(e)) end
    end
    return wrong
end

return D
