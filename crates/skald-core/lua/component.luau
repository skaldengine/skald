local K = require("skald/component/kind")
local F = require("skald/component/field")
local L = require("skald/component/life")
local S = require("skald/component/keep")
local signals = require("skald/signals")
local M = {}
local objects = L.on
local begun = false
signals.views = objects

local function said(e) return if type(e) == "string" then e else _objects.said(e) end
local function try(e, f, ...)
    local ok, made = pcall(f, ...)
    if not ok then error(`{said(e)}: {_objects.plain(made)}`, 0) end
    return made
end
local function twice(e, word)
    error(`{said(e)} has a component '{word}' already. Take it with get("{word}") or drop it first`, 0)
end
local function names(all)
    local list = {}
    for name in all do
        table.insert(list, name)
    end
    table.sort(list)
    return list
end
local function known(name)
    if type(name) ~= "string" then error('write the name of a component as a text, for example "light"', 0) end
    local kind, problem = K.of(name)
    if not kind then error(problem, 0) end
    return kind
end

local function touched(event)
    local a, b = event.a or event.who, event.b or event.by
    local sides = { { a, event.a_body, b }, { b, event.b_body, a } }
    for i, side in sides do
        if side[2] == side[1] then side[2] = nil end
        for k = 1, 2 do
            local all = side[k] and objects[side[k]]
            if not all then continue end
            local hit = {
                pos = event.pos, speed = event.speed, impulse = event.impulse,
                normal = if event.normal and i == 2 then -event.normal else event.normal,
                material = if i == 1 then event.b_material else event.a_material,
                own_material = if i == 1 then event.a_material else event.b_material,
            }
            for _, name in names(all) do
                local c = all[name]
                if c and c._.on then L.call(c, "touched", side[3], hit) end
            end
        end
    end
end
local function begin()
    begun = true
    on_tick(L.tick, -49)
    on_draw(L.draw)
    on("touch", touched)
    S.begin()
end
function _objects.free(f)
    local before = _now.of
    _now.of = nil
    f()
    _now.of = before
end

local function make(e, kind, raw)
    if not begun then _objects.free(begin) end
    local values = F.all(e, kind, raw, kind.word)
    local active = raw.active ~= false
    local c = values
    local first = table.clone(values)
    c.object = e
    c._ = {
        id = e.id, kind = kind, first = first, active = active, given = active, awake = _objects.awake(e), on = false,
        zone = e._place, key = S.key(e, kind.name), of = e,
    }
    setmetatable(c, kind.meta)
    objects[e] = objects[e] or {}
    objects[e][kind.name] = c
    S.hold(c._)
    S.recall(c)
    L.join(c)
    return c
end
local function close(e, name)
    local all = objects[e]
    local c = all and all[name]
    if not c then return end
    L.close(c)
    if all[name] == c then all[name] = nil end
    if next(all) == nil and objects[e] == all then objects[e] = nil end
end

function M.check(e, all, partly)
    for name, raw in all do
        try(e, function()
            local kind = known(name)
            if not kind.engine and raw ~= false then
                F.all(nil, kind, F.table(kind, raw, kind.word), kind.word, partly)
            end
        end)
    end
end
function M.wire(list)
    local made = {}
    for _, one in list do
        local e, all = one[1], one[2]
        if one[3] then M.merged(e, all, one[3]) end
        for _, name in names(all) do
            if all[name] == false then continue end
            local ok, text = pcall(function()
                local kind = known(name)
                if not kind.engine then table.insert(made, make(e, kind, F.table(kind, all[name], kind.word))) end
            end)
            if not ok then _objects.fault(e, name, "", _objects.plain(text)) end
        end
    end
    for _, c in made do
        L.settle(c)
    end
end
function M.get(e, name)
    local kind = try(e, known, name)
    if kind.engine then return _objects.engine(e, kind.name) end
    local all = objects[e]
    local c = all and all[kind.name]
    return if c and not c._.over then c else nil
end
function M.add(e, name, raw)
    local kind = try(e, known, name)
    if kind.engine then
        if _objects.engine(e, kind.name) then twice(e, kind.word) end
        _objects.give(e, kind.name, if raw == nil then true else raw)
        return _objects.engine(e, kind.name)
    end
    local old = objects[e] and objects[e][kind.name]
    if old and not old._.over then twice(e, kind.word) end
    if old then close(e, kind.name) end
    local c = try(e, function() return make(e, kind, F.table(kind, raw, kind.word)) end)
    L.settle(c)
    return c
end
function M.drop(e, name)
    local kind = try(e, known, name)
    if kind.engine then return _objects.take(e, kind.name) end
    local had = objects[e] ~= nil and objects[e][kind.name] ~= nil
    close(e, kind.name)
    return had
end
function M.send(list, what, ...)
    local count = 0
    for _, e in list do
        local all = objects[e]
        if not all then continue end
        for _, name in names(all) do
            local c = all[name]
            if not c or not c._.on then continue end
            local f = c._.kind.class[what]
            if type(f) ~= "function" then continue end
            count += 1
            L.call(c, what, ...)
        end
    end
    return count
end
function M.switched(list)
    local on = _objects.awake(list[1])
    local first, last, by = 1, #list, 1
    if not on then
        first, last, by = last, first, -1
    end
    for i = first, last, by do
        local e = list[i]
        local all = objects[e]
        if not all then continue end
        local awake, order = _objects.awake(e), names(all)
        for k = 1, #order do
            local c = all[order[if on then k else #order + 1 - k]]
            if c and c._.awake ~= awake then
                c._.awake = awake
                L.settle(c)
            end
        end
    end
end
function M.leaving(list)
    for i = #list, 1, -1 do
        local all = objects[list[i]]
        local order = if all then names(all) else {}
        for k = #order, 1, -1 do
            close(list[i], order[k])
        end
    end
end
function M.sweep()
    local gone = {}
    for e in objects do
        if not e.alive then table.insert(gone, e) end
    end
    table.sort(gone, function(a, b) return a.id < b.id end)
    M.leaving(gone)
end
function M.leave()
    local all = {}
    for e in objects do
        table.insert(all, e)
    end
    M.leaving(_objects.order(all))
end
function M.every(name)
    local kind, out = known(name), {}
    if kind.engine then
        for _, e in world:all() do
            table.insert(out, _objects.engine(e, kind.name))
        end
        return out
    end
    for e, all in objects do
        local c = all[kind.name]
        if c and not c._.over and e.alive then table.insert(out, c) end
    end
    table.sort(out, function(a, b) return a._.id < b._.id end)
    return out
end
function M.signal(name, on)
    if type(name) ~= "string" then error('write signal("name") or signal("name", false)', 0) end
    if not begun then _objects.free(begin) end
    signals.set(name, on ~= false)
end
function M.class(name) return known(`game:{name}`).class end
require("skald/component/copy")(M, try, known)
function M.renew()
    for _, d in K.renew() do
        for _, all in objects do
            for _, c in all do
                local l = c._
                if l.kind ~= d.kind then continue end
                for name, field in d.kind.fields do
                    if not d.old[name] and rawget(c, name) == nil then
                        rawset(c, name, F.default(c.object, field, `{d.kind.word}.{name}`))
                    end
                end
                if l.broken then
                    if l.broken == "start" or l.broken == "go" then l.begun = false end
                    l.over, l.broken, l.on, l.up = false, nil, false, false
                end
            end
        end
    end
    L.recount()
    for _, all in table.clone(objects) do
        for _, name in names(all) do
            L.settle(all[name])
        end
    end
end

return M
