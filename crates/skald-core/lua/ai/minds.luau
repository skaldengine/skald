-- Verhalten als Textdatei: `minds/<name>.toml` nennt mit `like` ein Vorbild und ändert daran, was es will.
--   ai.make(e, "captain", { route = { … } })          oder in der Szene: parts.mind = { is = "captain" }
local P = require("skald/parts")
local kinds = require("skald/ai/kinds")
local blocks = require("skald/ai/blocks")
local spots = require("skald/ai/spots")
local boss = require("skald/ai/boss/check")
local orders = require("skald/ai/companion/orders")
local down = require("skald/ai/companion/down")
local deeds = require("skald/ai/memory/deeds")
local who = require("skald/who")
local M = {}

local may = P.may
local N, S, L, T, Y, A = may("number"), may("string"), may("list"), may("table"), may("boolean"), may("any")
-- Für jede Art
local EVERY = {
    like = S, team = S, friends = L, squad = S, hp = N, poise = N, poise_regen = N, senses = T, search = N,
    lose = N, every = N, data = T, home = A, tactics = T, drop = L, help = S, clips = T,
    law = N, reports = Y, ties = T, remembers = N, far = N, keys = L, ["do"] = L,
}
local MELEE = {
    route = L, post = A, yaw = N, walk = N, wait = N, attacks = L, speed = N, stalk = N, combo = N, rest = L, ring = L,
    retreat = N, flank = N,
}
local WILD = { attacks = L, roam = N, walk = N, stalk = N, brave = N, speed = N, rest = L, ring = L }
local PEOPLE = {
    plan = L, safe = S, shy = Y, speed = N, call = N, social = N, shelter = S, wary = N, spread = N, lines = T,
}
local KEYS = {
    guard = MELEE,
    melee = MELEE,
    archer = {
        route = L, post = A, yaw = N, walk = N, wait = N, speed = N, arrow = S, bow = T, stay = Y, cover = Y, duck = S,
    },
    beast = WILD,
    pack = WILD,
    civilian = PEOPLE,
    villager = PEOPLE,
    trader = {
        plan = L, safe = S, shy = Y, speed = N, call = N, stall = S, open = L, greet = N, lines = T, yaw = N,
        refuses = N,
    },
    boss = {
        route = L, post = A, yaw = N, walk = N, wait = N, attacks = L, speed = N, stalk = N, rest = L, ring = L,
        pattern = L, phase = L, react = L, tell = T, leash = N, resets = Y,
    },
    companion = {
        of = S, attacks = L, bow = T, arrow = S, cover = Y, duck = S, speed = N, walk = N, stalk = N, combo = N,
        rest = L, ring = L, retreat = N, guard = N, stance = S, order = S, catch_up = N, begs = N, mends = N, down = T,
    },
    mind = {},
}
local CLIPS = { calm = S, combat = S, hurt = S, death = S, talk = S }
local TACTICS = { flankers = N, morale = N, regroup = N, rally = A, advance = N, together = Y }

function M.kinds()
    local l = {}
    for n in KEYS do
        table.insert(l, n)
    end
    table.sort(l)
    return l
end

local function is_list(t) return type(t) == "table" and (#t > 0 or next(t) == nil) end
local function join(a, b)
    local out = table.clone(a)
    for _, v in b do
        table.insert(out, v)
    end
    return out
end
-- `more` geht vor. Tabellen werden gemischt, Listen ersetzt, nur [[do]] und drop kommen dazu
local function merge(base, more)
    local out = table.clone(base)
    for k, v in more do
        local old = out[k]
        if (k == "do" or k == "drop") and is_list(old) and is_list(v) then
            out[k] = join(old, v)
        elseif type(old) == "table" and type(v) == "table" and not is_list(old) and not is_list(v) then
            out[k] = merge(old, v)
        else
            out[k] = v
        end
    end
    return out
end

-- Wo ein Eintrag steht: "minds/captain.toml:12". Nur für die aus Dateien
local from = setmetatable({}, { __mode = "k" })
local function mark(list, file, lines)
    for k, b in list or {} do
        if type(b) == "table" and lines[k] then from[b] = `{file}:{lines[k]}` end
    end
end

-- Was in `kind` stehen darf. Fehler nennen Datei oder Ding
local function check(kind, raw, where)
    local keys = table.clone(EVERY)
    for k, v in KEYS[kind] do
        keys[k] = v
    end
    local o = P.options({ keys = keys }, raw, where)
    if o.attacks then blocks.attacks(o.attacks, where .. ".attacks") end
    if o.plan then blocks.plan(o.plan, where .. ".plan") end
    if o.bow then blocks.bow(o.bow, where .. ".bow") end
    for _, k in { "rest", "ring", "open" } do
        if o[k] then blocks.pair(o[k], `{where}.{k}`) end
    end
    if o.tactics then P.options({ keys = TACTICS }, o.tactics, where .. ".tactics") end
    for name, like in o.ties or {} do
        if type(like) ~= "number" or like < -1 or like > 1 then
            error(`{where}.ties.{name} has to be a number from -1 (hates) to 1 (likes)`, 0)
        end
    end
    if o.clips then
        local c = P.options({ keys = CLIPS }, o.clips, where .. ".clips")
        if c.combat and not c.calm then error(`{where}.clips needs 'calm' as well, for after the fight`, 0) end
    end
    if kind == "boss" then boss.items(o, where, from) end
    if kind == "companion" then
        orders.check(o, where)
        if o.down then down.read(o.down, where) end
    end
    for k, b in o["do"] or {} do
        blocks.read(b, `{from[b] or where}: do[{k}]`)
    end
    return o
end

-- Eine Datei mit ihren Vorbildern. Rückgabe: Art und Angaben
local files, checked = {}, false
local function read(name, trail)
    if files[name] then return files[name].kind, files[name].o end
    local file = `minds/{name}.toml`
    if table.find(trail, name) then error(`{file}: like goes round in a circle: {table.concat(trail, ", ")}`, 0) end
    table.insert(trail, name)
    local raw = data("minds/" .. name)
    local like = if raw.like == nil then "mind" else raw.like
    if type(like) ~= "string" then error(`{file}: like has to be a name`, 0) end
    local kind, base = like, {}
    -- Eine Datei geht vor. Nur wer so heißt wie sein Vorbild, meint das eingebaute
    if like ~= name and table.find(folder("minds"), like) then
        kind, base = read(like, trail)
    elseif not KEYS[like] then
        local all = join(M.kinds(), folder("minds"))
        error(`{file}: there is nothing called '{like}'. There are: {table.concat(all, ", ")}`, 0)
    end
    for _, list in { "do", "attacks", "pattern", "phase", "react" } do
        if type(raw[list]) == "table" then mark(raw[list], file, _lines("minds/" .. name, list)) end
    end
    local o = merge(base, check(kind, raw, file))
    -- Namen können aus dem Vorbild kommen, also erst jetzt. Einem Vorbild darf noch etwas fehlen
    if kind == "boss" and o.attacks then boss.build(o, file, from) end
    o.like = nil
    files[name] = { kind = kind, o = o }
    return kind, o
end

-- Wie heißt sie, und was gilt für sie? Beim ersten Mal werden alle Dateien geprüft, auch die gerade niemand braucht
function M.read(name)
    local all = folder("minds")
    if not checked then
        checked = true
        for _, n in all do
            read(n, {})
        end
        deeds.all()
    end
    if table.find(all, name) then return read(name, {}) end
    if KEYS[name] then return name, {} end
    error(`there is no mind '{name}'. There are: {table.concat(join(M.kinds(), all), ", ")}`, 0)
end
-- Dasselbe mit eigenen Angaben darüber
function M.merged(name, more, where)
    local kind, base = M.read(name)
    local own = check(kind, more or {}, where)
    local o = merge(base, own)
    -- Ein Begleiter darf auch nur mitkommen
    if KEYS[kind].attacks and not o.attacks and kind ~= "companion" then
        error(`{where}: a {kind} needs attacks, a list with clip, damage and reach = [from, to] for each`, 0)
    end
    if kind == "archer" and not o.bow then error(`{where}: an archer needs a bow with damage and a clip`, 0) end
    if kind == "boss" then boss.build(o, where, from) end
    return kind, o
end

-- Orte: drei Zahlen, ein Ding oder ein Ort aus [[nav.spot]]
local function place(v, where)
    if type(v) == "vector" then return v end
    if type(v) == "table" and #v == 3 then return v3(v[1], v[2], v[3]) end
    if type(v) == "string" then
        local e = world:find(v)
        if e then return e.pos end
        local s = spots.named(v)
        if s then return s.pos end
        error(`{where}: nothing in this scene is called '{v}'`, 0)
    end
    error(`{where} has to be [x, y, z] or the name of something in the scene`, 0)
end

local used = false
-- Einer Figur ein Verhalten geben. more: wie in der Datei, geht vor
function M.make(e, name, more)
    if type(e) == "string" then e = world:find(e) end
    if not e then error(`ai.make("{name}") needs a character, got nil`, 2) end
    local where = `{if e.name ~= "" then e.name else e.model} ({name})`
    local kind, o = M.merged(name, more, where)
    o = table.clone(o)
    for _, k in { "home", "post" } do
        if o[k] ~= nil then o[k] = place(o[k], `{where}.{k}`) end
    end
    if o.route then
        local list = {}
        for k, v in o.route do
            list[k] = place(v, `{where}.route[{k}]`)
        end
        o.route = list
    end
    if o.tactics and o.tactics.rally then
        o.tactics = table.clone(o.tactics)
        o.tactics.rally = place(o.tactics.rally, where .. ".tactics.rally")
    end
    o.data, o.from, o.where = table.clone(o.data or {}), from, where
    o.options, o.fight = {}, {}
    for k, b in o["do"] or {} do
        local opt, fight = blocks.make(b, `{where}: do[{k}]`, place)
        opt.at = from[b]
        table.insert(if fight then o.fight else o.options, opt)
    end
    -- Wer kämpft, braucht ein Leben, das man ihm nehmen kann
    if not o.hp and (o.attacks or o.bow or #o.fight > 0) then o.hp = 60 end
    used = true
    local me = kinds[kind](e, o)
    if name ~= kind then
        me.kind, me.file = name, `minds/{name}.toml`
    end
    return me
end

-- Spieler ohne Mannschaft gehören zu "player", sonst sähe sie niemand
local next_look = 0
function M.update()
    if not used or time.now < next_look then return end
    next_look = time.now + 0.5
    for _, p in who.all() do
        if p.e.team == "" then
            local h = P.of(p.e, "health")
            p.e.team = if h and h.team ~= "" then h.team else "player"
        end
    end
end

return M
