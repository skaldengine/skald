-- Bauteile an Dingen: `parts.door = { … }` in einer Szene, oder parts.add(e, "door", { … }) im Skript.
-- Ein Bauteil steht in skald/parts/<name>, in scripts/parts/<name>.luau des Spiels oder in parts/ eines Pakets.
local P = {}
local BUILT_IN = {
    "door", "switch", "use", "trigger", "pickup", "health", "hurt", "checkpoint", "spawn", "mover", "spin", "bounce",
    "mind", "clip",
}
local kinds, by = {}, {} -- Art nach Name; Ding → Name → Bauteil
local order, drawn = {}, {} -- was tick und was draw hat, in der Reihenfolge, in der es kam
local signals, begun = {}, false

-- Statt eines Vorgabewerts: Die Angabe muss sein, oder sie darf fehlen
function P.need(what) return { must = true, what = what } end
function P.may(what) return { may = true, what = what } end

local function sort_of(v)
    if type(v) ~= "table" then return type(v) end
    return if v.what then v.what elseif #v > 0 or next(v) == nil then "list" else "table"
end
local function names(t)
    local l = {}
    for k in t do
        table.insert(l, k)
    end
    table.sort(l)
    return table.concat(l, ", ")
end
function P.kinds()
    local l = {}
    for _, n in BUILT_IN do
        l[n] = true
    end
    for n in _parts() do
        l[n] = true
    end
    local out = {}
    for n in l do
        table.insert(out, n)
    end
    table.sort(out)
    return out
end
local function kind(name, where)
    if kinds[name] then return kinds[name] end
    local own = _parts()[name]
    if not own and not table.find(BUILT_IN, name) then
        error(`{where}: there is no part '{name}'. There are: {table.concat(P.kinds(), ", ")}`, 0)
    end
    local k = require(own or "skald/parts/" .. name)
    if type(k) ~= "table" then error(`{own}.luau has to return a table, see building-blocks.md`, 0) end
    k.name, k.keys = name, k.keys or {}
    k.__index = k
    kinds[name] = k
    return k
end
local function convert(v, d, where)
    local want, have = sort_of(d), type(v)
    if want == "any" then return v end
    if want == "vector" then
        if have == "vector" then return v end
        if have == "table" and #v == 3 then return v3(v[1], v[2], v[3]) end
        error(`{where} has to be three numbers`, 0)
    end
    if want == "list" or want == "table" then
        if have == "table" then return v end
        if have == "vector" and want == "list" then return { v.x, v.y, v.z } end
        -- Ein einzelner Name darf ohne Klammern stehen
        if want == "list" then return { v } end
    end
    if have ~= want then error(`{where} has to be a {want}, not {have}`, 0) end
    return v
end
-- Angaben prüfen und Vorgaben ergänzen. k.keys: Name → Vorgabe, P.need oder P.may
local function options(k, raw, where)
    local o = {}
    for key, d in k.keys do
        if type(d) ~= "table" then
            o[key] = d
        elseif not d.what then
            o[key] = table.clone(d)
        end
    end
    for key, v in raw do
        local d = k.keys[key]
        if d == nil then error(`{where} has no key '{key}'. Its keys: {names(k.keys)}`, 0) end
        o[key] = convert(v, d, `{where}.{key}`)
    end
    for key, d in k.keys do
        if type(d) == "table" and d.must and o[key] == nil then error(`{where} needs '{key}'`, 0) end
    end
    return o
end
P.options = options

local function called(e) return if e.name ~= "" then e.name else e.model end
local function find(e)
    if type(e) == "string" then
        local n = e
        e = world:find(n)
        if not e then error(`there is nothing called '{n}' in this scene`, 3) end
    end
    return e
end
-- Was über einen Spielstand hinweg bleibt: Ort beim Aufstellen und der eigene Stand
local function key_of(e, home)
    local h = home * 10
    return `{called(e)} {math.round(h.x)} {math.round(h.y)} {math.round(h.z)}`
end
local function past(p, name)
    if not world.restored or not store._parts then return end
    local all = store._parts[world.scene]
    if not all then return end
    -- Ein Ding, das ein Bauteil bewegt hat, steht im Spielstand woanders: Dann hilft sein Name
    local s = all[p.key .. " " .. name]
    if not s and p.e.name ~= "" then
        for k, v in all do
            if v.who == p.e.name and v.part == name then s = v end
        end
    end
    if not s then return end
    if s.home then p.home, p.yaw = v3(s.home[1], s.home[2], s.home[3]), s.yaw end
    return s.state
end

local function step(dt)
    for i = #order, 1, -1 do
        if order[i].gone then table.remove(order, i) end
    end
    for _, p in table.clone(order) do
        if p.gone then continue end
        if p.e.alive then p:tick(dt) else P.remove(p.e, p.name) end
    end
end
local function paint()
    for i = #drawn, 1, -1 do
        local p = drawn[i]
        if p.gone then table.remove(drawn, i) elseif p.e.alive then p:draw() end
    end
end
local function begin()
    begun = true
    on_tick(step, -50)
    on_draw(paint)
    on("saving", function()
        local all = {}
        for e, list in by do
            for name, p in list do
                if not e.alive or not p.state then continue end
                local h = p.home
                local s = { who = e.name, part = name, state = p:state(), home = { h.x, h.y, h.z }, yaw = p.yaw }
                all[p.key .. " " .. name] = s
            end
        end
        local saved = store._parts or {}
        saved[world.scene] = all
        store._parts = saved
    end)
end

function P.add(e, name, raw)
    e = find(e)
    local where = `{called(e)}: parts.{name}`
    local k = kind(name, where)
    if not begun then begin() end
    if by[e] and by[e][name] then P.remove(e, name) end
    local o = options(k, raw or {}, where)
    -- `new` darf schon wissen, wo das Ding zu Hause ist
    local p = { e = e, o = o, name = name, home = e.pos, yaw = e.yaw, where = where }
    p.key = key_of(e, p.home)
    local old = past(p, name)
    setmetatable(p, k)
    for key, v in if k.new then k.new(e, o, p) or {} else {} do
        p[key] = v
    end
    by[e] = by[e] or {}
    by[e][name] = p
    if k.tick then table.insert(order, p) end
    if k.draw then table.insert(drawn, p) end
    if old ~= nil and k.restore then p:restore(old) end
    return p
end
function P.of(e, name)
    if type(e) == "string" then e = world:find(e) end
    local l = e and by[e]
    return l and l[name]
end
function P.remove(e, name)
    local p = by[e] and by[e][name]
    if not p then return end
    p.gone, by[e][name] = true, nil
    if next(by[e]) == nil then by[e] = nil end
    if p.removed then p:removed() end
end
function P.all(name)
    local out = {}
    for e, l in by do
        if l[name] and e.alive then table.insert(out, l[name]) end
    end
    table.sort(out, function(a, b) return a.e.id < b.e.id end)
    return out
end

-- Schalter ------------------------------------------------------------------
-- Ein Schalter, den ein Skript selbst bedient: needs = ["alarm"] fragt danach
function P.signal(name, on)
    local new = signals[name] ~= on
    signals[name] = on
    if new then emit("switched", { name = name, on = on }) end
end
-- Ding mit diesem Namen, zuerst im selben Prefab
function P.named(name, near)
    local own = near and near.name:match("^(.*/)")
    return own and world:find(own .. name) or world:find(name)
end
function P.on(name, near)
    if signals[name] ~= nil then return signals[name] end
    local e = P.named(name, near)
    local l = e and by[e]
    if not l then return false end
    for _, n in { "switch", "trigger", "door" } do
        if l[n] then return l[n].on end
    end
    for _, p in l do
        if type(p.on) == "boolean" then return p.on end
    end
    return false
end
-- Sind die Schalter an, die dieses Bauteil verlangt? Ohne `needs` immer
function P.ready(p)
    local l = p.o.needs
    if #l == 0 then return true end
    local n = 0
    for _, name in l do
        if not p.checked and signals[name] == nil and not P.named(name, p.e) then
            error(`{p.where}: needs = "{name}", but nothing in this scene is called that`, 0)
        end
        if P.on(name, p.e) then n += 1 end
    end
    p.checked = true
    return if p.o.any then n > 0 else n == #l
end

-- Aus der Szene, `raw` sind die Angaben aus einem Skript mit seinen Funktionen
function P._give(e, raw)
    local all = raw or e.parts or {}
    local list = {}
    for name in all do
        table.insert(list, name)
    end
    table.sort(list)
    for _, name in list do
        P.add(e, name, all[name])
    end
end

return P
