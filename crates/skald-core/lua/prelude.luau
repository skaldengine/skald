math.random = function(a, b)
    if a == nil then return world:random(0, 1) end
    if b == nil then
        a, b = 1, a
    end
    return math.floor(world:random(a, b + 0.9999))
end

math.randomseed = function() end
os = { clock = function() return time.now end }

function rand(a, b) return world:random(a or 0, b or 1) end
function v3(x, y, z) return vector.create(x or 0, y or 0, z or 0) end
UP = v3(0, 1, 0)
function flat(v) return vector.create(v.x or 0, 0, v.z or 0) end
function dist(a: vector, b: vector)
    local d = a - b
    return vector.magnitude(vector.create(d.x, 0, d.z))
end
function lerp(a, b, t) return a + (b - a) * t end
function clamp(x, a, b) return math.max(a, math.min(b, x)) end

function smooth(t)
    t = clamp(t, 0, 1)
    return t * t * (3 - 2 * t)
end

function damp(a, b, rate, dt) return a + (b - a) * (1 - math.exp(-rate * dt)) end
function wrap(a) return (a + 180) % 360 - 180 end
function yaw_to(a: vector, b: vector) return math.deg(math.atan2(-(b.x - a.x), -(b.z - a.z))) end

function dir_of(yaw)
    local r = math.rad(yaw)
    return v3(-math.sin(r), 0, -math.cos(r))
end

function turn(e, yaw, rate, dt)
    e.heading = yaw
    e.yaw = e.yaw + clamp(wrap(yaw - e.yaw), -rate * dt, rate * dt)
end

local running = {}
local current = {}
local frozen = false
local now = { of = nil, guard = nil, failed = nil }
_now = now
function now.free(f, ...)
    local before = now.of
    now.of = nil
    local made = f(...)
    now.of = before
    return made
end
local late = _late or function() return false end
local fault = _fault or function() end

local function plain(e) return debug.traceback(tostring(e), 2) end
local function trace(e)
    fault(e)
    return debug.traceback(tostring(e), 2)
end
local function add_to(wrong, why)
    if not why then return wrong end
    wrong = wrong or {}
    table.insert(wrong, why)
    return wrong
end
local function try(wrong, f, ...)
    local ok, why = xpcall(f, trace, ...)
    return if ok then wrong else add_to(wrong, tostring(why))
end
local function raise(wrong)
    if wrong then error(table.concat(wrong, "\n"), 0) end
end

local function resume(t, ...)
    local before = now.of
    now.of = t.of
    local ok, kind, arg, arg2 = coroutine.resume(t.co, ...)
    now.of = before
    if not ok then
        t.dead = true
        if t.excuse and t.excuse(t) then return nil end
        fault(kind, t.co)
        local text = debug.traceback(t.co, tostring(kind))
        if not t.of then return text end
        now.failed(t.of, t.what or "go", text)
        return nil
    end
    t.dead = t.dead or coroutine.status(t.co) == "dead"
    t.kind, t.arg, t.arg2 = kind, arg, arg2
    return nil
end

local function holds(t)
    local ok, value = xpcall(t.arg, if t.excuse then plain else trace)
    if ok then return value, nil end
    t.dead = true
    if t.excuse and t.excuse(t) then return false, nil end
    if not t.of then return false, tostring(value) end
    now.failed(t.of, "wait_for", tostring(value))
    return false, nil
end

function go(f, ...)
    local t = { co = coroutine.create(f), of = now.of }
    local why = resume(t, ...)
    if why then error(why, 0) end
    if not t.dead then table.insert(running, t) end
    return t
end

function stop(t)
    if t then t.dead = true end
end

function freeze(on)
    if on == frozen then return end
    frozen = on
    local me = coroutine.running()
    for _, list in { running, current } do
        for _, t in list do
            t.held = on and t.co ~= me
        end
    end
end

function wait(s) return coroutine.yield("time", s or 0) end
function wait_real(s) return coroutine.yield("real", s or 0) end
function wait_for(f, max) return coroutine.yield("cond", f, max) end

function tween(s, f)
    if s <= 0 then f(1) end
    local t = 0
    while t < s do
        t = math.min(t + coroutine.yield("time", 0), s)
        f(smooth(t / s))
    end
end

function tween_real(s, f)
    if s <= 0 then f(1) end
    local t = 0
    while t < s do
        t = math.min(t + coroutine.yield("real", 0), s)
        f(smooth(t / s))
    end
end

local ticks, draws = {}, {}

local function add(list, f, order)
    local e = { f = f, order = order or 0 }
    local i = #list + 1
    while i > 1 and list[i - 1].order > e.order do
        i -= 1
    end
    table.insert(list, i, e)
    return function()
        e.over = true
        local k = table.find(list, e)
        if k then table.remove(list, k) end
    end
end

local function guarded(what, f) return if now.of then now.guard(now.of, what, f) else f end
local function owned(off) return if now.of then now.own(now.of, off) else off end
function on_tick(f, order) return owned(add(ticks, guarded("on_tick", f), order)) end
function on_draw(f, order) return owned(add(draws, guarded("on_draw", f), order)) end

function _paint()
    local wrong = nil
    for _, e in table.clone(draws) do
        if not e.over then wrong = try(wrong, e.f) end
        if wrong and late() then break end
    end
    raise(wrong)
end

local function go_on(t, dt, real)
    if t.who and not t.who.alive then t.dead = true end
    local c = t.of and t.of._
    if c and c.over then t.dead = true end
    if t.dead or t.held or (c and not c.on) then return nil end
    local due, value, why = false, dt, nil
    if t.kind == "time" then
        t.arg -= dt
        due = t.arg <= 1e-5
    elseif t.kind == "real" then
        t.arg -= real
        due = t.arg <= 1e-5
        value = real
    else
        if t.arg2 then
            t.arg2 -= dt
        end
        value, why = holds(t)
        due = not t.dead and (value or (t.arg2 and t.arg2 <= 0))
    end
    return if due then resume(t, value) else why
end

function _advance(dt, real)
    now.of = nil
    local wrong = nil
    for _, e in table.clone(ticks) do
        if not e.over then wrong = try(wrong, e.f, dt, if frozen then 0 else real) end
        if wrong and late() then break end
    end
    local list = running
    running, current = {}, list
    for _, t in list do
        if wrong and late() then break end
        wrong = add_to(wrong, go_on(t, dt, real))
    end
    local new = running
    running, current = {}, {}
    for _, t in list do
        if not t.dead then table.insert(running, t) end
    end
    for _, t in new do
        if not t.dead then table.insert(running, t) end
    end
    raise(wrong)
end

local listeners = {}

function on(kind, f)
    listeners[kind] = listeners[kind] or {}
    local e = { f = guarded(`on("{kind}")`, f) }
    table.insert(listeners[kind], e)
    return owned(function()
        e.over = true
        local l = listeners[kind]
        local i = table.find(l, e)
        if i then table.remove(l, i) end
    end)
end

function _dispatch(kind, e)
    local list, wrong = listeners[kind], nil
    if not list then return end
    local before = now.of
    if #list == 1 and not before then
        list[1].f(e)
        return
    end
    now.of = nil
    for _, l in table.clone(list) do
        if not l.over then wrong = try(wrong, l.f, e) end
        if wrong and late() then break end
    end
    now.of = before
    raise(wrong)
end

emit = _dispatch

local file = require
function require(name)
    local own = type(name) == "string" and string.match(name, "^components/([%w_]+)$")
    if own and _objects.kind(`game:{own}`) then return file("skald/component").class(own) end
    return now.free(file, name)
end
function signal(name, on) file("skald/component").signal(name, on) end

local function verdict(ok, text) store._test = store._test or { ok = ok, text = text or "" } end
function pass(text) verdict(true, text) end
function fail(text) verdict(false, text) end

function fade_to(v, s)
    local a = world.fade
    tween_real(s, function(k) world.fade = lerp(a, v, k) end)
end

function change_scene(name, s)
    go(function()
        fade_to(0, s or 0.8)
        world:load(name)
    end)
end

function _show(v, depth)
    depth = depth or 0
    if type(v) ~= "table" then
        return if type(v) == "string" and depth > 0 then string.format("%q", v) else tostring(v)
    end
    if depth > 3 then return "{…}" end
    local out = {}
    for i, x in ipairs(v) do
        table.insert(out, _show(x, depth + 1))
    end
    for k, x in pairs(v) do
        if type(k) ~= "number" or k > #v then table.insert(out, tostring(k) .. "=" .. _show(x, depth + 1)) end
    end
    return "{" .. table.concat(out, ", ") .. "}"
end
