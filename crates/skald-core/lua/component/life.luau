local K = require("skald/component/kind")
local L = { on = {} }
local objects = L.on
local now = _now
local fault = _fault or function() end
local ticks, draws, fresh = {}, {}, {}
local busy, stale = false, false

local function silence(c)
    local l = c._
    local ears = l.ears
    l.ears = nil
    for off in ears or {} do
        off()
    end
end
local function fail(c, what, text)
    local l = c._
    if l.starting then what = "start" end
    if not l.over then
        l.on, l.over, l.broken, stale = false, true, what, true
        silence(c)
    end
    _objects.fault(c.object, l.kind.word, what, text)
end
local function note(e)
    fault(e)
    return _objects.note(e)
end
local function run(c, what, f, ...)
    local before = now.of
    now.of = c
    local ok, text = xpcall(f, note, ...)
    now.of = before
    if not ok then fail(c, what, text) end
    return ok
end
local function call(c, what, ...)
    local f = c._.kind.class[what]
    return not f or run(c, what, f, c, ...)
end
L.run, L.call, L.fail = run, call, fail
now.failed = fail
function now.guard(c, what, f)
    return function(...)
        if c._.over then return end
        run(c, what, f, ...)
    end
end
function now.own(c, off)
    local l = c._
    local function done()
        if l.ears then l.ears[done] = nil end
        off()
    end
    if l.over then
        done()
        return done
    end
    l.ears = l.ears or {}
    l.ears[done] = true
    return done
end

local function start(c)
    c._.begun = true
    local f = c._.kind.class.start
    if not f then return end
    local before = now.of
    now.of, c._.starting = c, true
    local flow = go(f, c)
    flow.what = "start"
    now.of, c._.starting = before, false
end
function L.settle(c)
    local l = c._
    if l.over then return end
    local on = l.active and l.awake
    if on == l.on then return end
    l.on = on
    if on then
        if not l.begun then start(c) end
        if not l.on or l.over then return end
        l.up = true
        call(c, "enable")
    elseif l.up then
        l.up = false
        call(c, "disable")
    end
end
function L.close(c)
    local l = c._
    if l.over then return end
    l.on = false
    if l.up then
        l.up = false
        call(c, "disable")
    end
    if l.begun and not l.over then call(c, "removed") end
    l.on, l.over, stale = false, true, true
    silence(c)
end

local function listen(c, name, f)
    if type(name) ~= "string" or type(f) ~= "function" then
        error('write self:listen("name", function(event) … end)', 2)
    end
    local l = c._
    if l.over then return function() end end
    local before = now.of
    now.of = nil
    local off = on(name, function(event)
        if l.on then run(c, `listen("{name}")`, f, event) end
    end)
    now.of = before
    return now.own(c, off)
end
function K.dress(kind)
    kind.class.listen = listen
    if kind.meta then return end
    local class = kind.class
    kind.meta = {
        __index = function(c, name)
            local v = class[name]
            if v ~= nil or name ~= "active" then return v end
            local l = c._
            return l.active and not l.over
        end,
        __newindex = function(c, name, v)
            if name ~= "active" then
                rawset(c, name, v)
                return
            end
            if type(v) ~= "boolean" then error(`{kind.name}.active has to be true or false`, 2) end
            c._.active = v
            L.settle(c)
        end,
        __tostring = function(c) return `{kind.word} on {c.object}` end,
    }
end

local function before(a, b)
    local x, y = a._, b._
    if x.id ~= y.id then return x.id < y.id end
    return x.kind.name < y.kind.name
end
local function insert(list, c)
    local i = #list + 1
    while i > 1 and before(c, list[i - 1]) do
        i -= 1
    end
    table.insert(list, i, c)
end
local function clean(list)
    local k, count = 0, #list
    for i = 1, count do
        local c = list[i]
        if not c._.over then
            k += 1
            list[k] = c
        end
    end
    for i = count, k + 1, -1 do
        list[i] = nil
    end
end
local function enlist(c)
    local class = c._.kind.class
    if class.tick then insert(ticks, c) end
    if class.draw then insert(draws, c) end
end
local function tidy()
    if stale then
        clean(ticks)
        clean(draws)
        stale = false
    end
    if #fresh == 0 then return end
    for _, c in fresh do
        if not c._.over then enlist(c) end
    end
    table.clear(fresh)
end
function L.join(c) table.insert(fresh, c) end
function L.recount()
    table.clear(ticks)
    table.clear(draws)
    table.clear(fresh)
    for _, all in objects do
        for _, c in all do
            if not c._.over then enlist(c) end
        end
    end
end

local function round(list, what, dt)
    local at, count = 0, #list
    local function pass()
        while at < count do
            at += 1
            local c = list[at]
            if c._.on then
                now.of = c
                c._.kind.class[what](c, dt)
            end
        end
    end
    busy = true
    while at < count do
        local ok, text = xpcall(pass, note)
        if not ok then fail(list[at], what, text) end
    end
    busy, now.of = false, nil
end
function L.tick(dt)
    if busy then return end
    tidy()
    if #ticks > 0 then round(ticks, "tick", dt) end
end
function L.draw()
    if busy then return end
    tidy()
    if #draws > 0 then round(draws, "draw") end
end

return L
