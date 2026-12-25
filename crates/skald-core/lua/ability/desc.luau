-- Fähigkeiten und Zustände lesen: `abilities/<name>.toml`, `buffs.toml`. Unbekannte Schlüssel sind Fehler.
local fill = require("skald/arms/desc").fill
local M = { sheets = {}, states = {}, kinds = {} }

local ABILITY = {
    title = "", text = "", icon = "", cost = {}, cooldown = 0, charges = 1, target = "self", range = 20, sight = true,
    cast = 0, hold = 0, every = 0.5, recover = 0, move = 1, breaks = {}, queue = 0.25, group = {}, clip = "",
    sound = "", needs = {}, blocked = { "stun", "silence" }, effect = {}, slot = "upper",
}
local BUFF = {
    title = "", icon = "", secs = 0, stacks = 1, add = {}, mul = {}, tags = {}, every = 0.5, effect = {}, shield = 0,
    resist = {}, last = {}, tint = {}, fx = {}, loop = "", sound = "",
}
-- Was jeder Effekt haben darf, dazu die Schlüssel seiner Art
local EVERY = { kind = "", at = "cast", on = "", area = {}, power = 1 }
local AREA = { radius = 4, who = "enemy", most = 99, sight = true, edge = 1, offset = 0 }
local TARGET = { "self", "ahead", "point", "enemy", "friend" }
local AT = { "start", "cast", "tick", "end" }

-- Eine Art von Effekt anmelden: ihre Schlüssel mit Vorgaben
function M.kind(name, keys) M.kinds[name] = keys end

local effects

local function effect(raw, at, bad, inside)
    local keys = M.kinds[raw.kind or ""]
    if not keys then
        local all = {}
        for k in M.kinds do
            table.insert(all, k)
        end
        table.sort(all)
        bad(`{at}: unknown kind '{raw.kind}'. Allowed: {table.concat(all, ", ")}`)
        return nil
    end
    local d = table.clone(EVERY)
    for k, v in keys do
        d[k] = v
    end
    if inside then d.on = "target" end
    local e = fill(raw, d, `{at}: {raw.kind}`, bad)
    if not table.find(AT, e.at) then bad(`{at}: at = "{e.at}" does not exist. Allowed: {table.concat(AT, ", ")}`) end
    if raw.area then e.area = fill(raw.area, AREA, `{at}: area`, bad) end
    if raw.effect then e.effect = effects(raw.effect, `{at}: {raw.kind}`, bad, true) end
    if type(raw.buff) == "table" then e.buff = M.state(raw.buff, `{at}: buff`, bad) end
    return e
end
function effects(list, at, bad, inside)
    local out = {}
    for i, r in list do
        local e = effect(r, `{at}: effect {i}`, bad, inside)
        if e then table.insert(out, e) end
    end
    return out
end
function M.state(raw, at, bad)
    local b = fill(raw, BUFF, at, bad)
    b.effect = effects(b.effect, at, bad, true)
    b.last = effects(b.last, `{at}: last`, bad, true)
    return b
end
function M.make(name, raw, bad)
    local at = `abilities/{name}.toml`
    local a = fill(raw, ABILITY, at, bad)
    a.name = name
    if a.title == "" then a.title = name end
    if not table.find(TARGET, a.target) then
        bad(`{at}: target = "{a.target}" does not exist. Allowed: {table.concat(TARGET, ", ")}`)
    end
    if a.hold > 0 and not (a.every > 0) then
        bad(`{at}: every = {a.every} never ends. With hold it has to be more than 0, for example 0.5`)
    end
    a.effect = effects(a.effect, at, bad)
    return a
end

local function strict(list)
    if #list > 0 then error(table.concat(list, "\n"), 0) end
end

function M.load(name)
    if not M.sheets[name] then
        local wrong = {}
        local a = M.make(name, data(`abilities/{name}`), function(t) table.insert(wrong, t) end)
        strict(wrong)
        M.sheets[name] = a
    end
    return M.sheets[name]
end
function M.define(name, raw)
    M.sheets[name] = M.make(name, raw, function(t) error(t, 0) end)
    return M.sheets[name]
end
-- Zustand aus buffs.toml oder einer mit `define_buff` angemeldeten Tabelle
function M.buff(name)
    if not M.states[name] then
        local raw = data("buffs")[name]
        if not raw then error(`buffs.toml has no [{name}]`, 0) end
        M.define_buff(name, raw)
    end
    return M.states[name]
end
function M.define_buff(name, raw)
    local wrong = {}
    local b = M.state(raw, `buffs.toml: [{name}]`, function(t) table.insert(wrong, t) end)
    strict(wrong)
    b.name = name
    M.states[name] = b
    return b
end

local function names_a_buff(list, have, at, bad)
    for _, e in list do
        if e.kind == "buff" and type(e.buff) == "string" and not have[e.buff] then
            bad(`{at}: buffs.toml has no [{e.buff}]`)
        end
        names_a_buff(e.effect or {}, have, at, bad)
    end
end
function M.check()
    local wrong = {}
    local function bad(t) table.insert(wrong, t) end
    local all = folder("abilities")
    local ok, have = pcall(data, "buffs")
    if not ok then have = {} end
    for n, raw in have do
        local b = M.state(raw, `buffs.toml: [{n}]`, bad)
        names_a_buff(b.effect, have, `buffs.toml: [{n}]`, bad)
    end
    for _, n in all do
        local fine, e = pcall(function()
            local a = M.make(n, data(`abilities/{n}`), bad)
            names_a_buff(a.effect, have, `abilities/{n}.toml`, bad)
        end)
        if not fine then bad(tostring(e)) end
    end
    return wrong
end

return M
