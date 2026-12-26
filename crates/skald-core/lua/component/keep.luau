local L = require("skald/component/life")
local signals = require("skald/signals")
local S = {}
local objects = L.on
local keeps, keeps_zones = _saves.keeps()
local SIGNALS = "[[signal]]"
local DEEPEST = 50
local past = nil

local function kept()
    if past then return past end
    past = (world.restored or keeps or keeps_zones) and store._components and store._components[world.scene] or {}
    for name, on in past[SIGNALS] or {} do
        if signals.list[name] == nil then signals.list[name] = on end
    end
    past[SIGNALS] = nil
    return past
end
local function pack(v, where, above)
    local kind = type(v)
    if kind == "vector" then return { _v = { v.x, v.y, v.z } } end
    if kind == "userdata" then return { _object = v.path } end
    if kind == "function" or kind == "thread" or kind == "table" and v._ then
        error(`{where} cannot be saved: only numbers, texts, true, false, vectors, objects and tables of them can`, 0)
    end
    if kind ~= "table" then return v end
    if table.find(above, v) then error(`{where} cannot be saved: it contains itself`, 0) end
    if #above == DEEPEST then
        error(`{where} cannot be saved: it is nested more than {DEEPEST} tables deep`, 0)
    end
    table.insert(above, v)
    local out, count = {}, #v
    for k, x in v do
        if type(k) ~= "string" and not (type(k) == "number" and k >= 1 and k <= count) then
            error(`{where} cannot be saved: its table has to be a list or have texts as names`, 0)
        end
        out[k] = pack(x, `{where}.{k}`, above)
    end
    table.remove(above)
    return out
end
local function unpack(v)
    if type(v) ~= "table" then return v end
    if v._v then return v3(v._v[1], v._v[2], v._v[3]) end
    if v._object then return world:find(v._object) end
    local out = {}
    for k, x in v do
        out[k] = unpack(x)
    end
    return out
end

local holds = setmetatable({}, { __mode = "v" })

function S.key(e, name)
    local path = if e.name ~= "" then e.path else ""
    local held = holds[`{path} {name}`]
    if path ~= "" and not (held and not held.over and held.of.alive) then return path end
    local at = (e._began or e.pos) * 10
    return `{if path ~= "" then path else e.model} {math.round(at.x)} {math.round(at.y)} {math.round(at.z)}`
end
function S.hold(l) holds[`{l.key} {l.kind.name}`] = l end
local function note(c, all)
    local l = c._
    local state = {}
    for _, name in l.kind.saves do
        local v = c[name]
        if name == "_state" and l.kind.class.state then v = c:state() end
        state[name] = pack(v, `{l.kind.word}.{name}`, {})
    end
    local other = l.active ~= l.given
    if next(state) == nil and not other then return end
    local s = { state = state }
    if other then s.active = l.active end
    if l.zone ~= world.scene then s.zone = l.zone end
    all[`{l.key} {l.kind.name}`] = s
end
local function try(c, all)
    local ok, text = pcall(note, c, all)
    if not ok then _objects.fault(c.object, c._.kind.word, "", _objects.plain(text)) end
end
function S.recall(c)
    local l, all = c._, kept()
    local key = `{l.key} {l.kind.name}`
    local s = all[key]
    if not s then return end
    all[key] = nil
    for name, v in s.state do
        if table.find(l.kind.saves, name) then rawset(c, name, unpack(v)) end
    end
    if s.active ~= nil then l.active = s.active end
end

local function save(leaving)
    local all = table.clone(kept())
    for _, list in objects do
        for _, c in list do
            if not c._.over then try(c, all) end
        end
    end
    if leaving then
        for key, s in table.clone(all) do
            if not (if s.zone then keeps_zones else keeps) then all[key] = nil end
        end
    end
    if next(signals.list) and (keeps or not leaving) then all[SIGNALS] = signals.list end
    local saved = store._components or {}
    saved[world.scene] = all
    store._components = saved
end
function S.begin()
    on("saving", function() save(false) end)
    on("_leaving", function()
        local scene, zones = _saves.keeps()
        if scene or zones then save(true) end
    end)
    on("zone", function(event)
        if event.here or not keeps_zones then return end
        for _, list in objects do
            for _, c in list do
                if c._.zone == event.name and not c._.over then try(c, kept()) end
            end
        end
    end)
    kept()
end

return S
