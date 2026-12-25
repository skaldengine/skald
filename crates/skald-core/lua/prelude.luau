-- Grundausstattung für alle Skripte: Abläufe (go/wait), Übergänge, Ereignisse, Rechenhilfen.
-- Zufall und Zeit kommen aus der Welt, damit Aufzeichnungen immer gleich ablaufen.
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
function flat(v) return v3(v.x, 0, v.z) end
function dist(a, b) return vector.magnitude(flat(a - b)) end
function lerp(a, b, t) return a + (b - a) * t end
function clamp(x, a, b) return math.max(a, math.min(b, x)) end

function smooth(t)
    t = clamp(t, 0, 1)
    return t * t * (3 - 2 * t)
end

-- Gleichmäßig annähern, unabhängig von der Bildrate
function damp(a, b, rate, dt) return a + (b - a) * (1 - math.exp(-rate * dt)) end
function wrap(a) return (a + 180) % 360 - 180 end
-- Blickrichtung (Grad) von a nach b. Vorne ist -z.
function yaw_to(a, b) return math.deg(math.atan2(-(b.x - a.x), -(b.z - a.z))) end

function dir_of(yaw)
    local r = math.rad(yaw)
    return v3(-math.sin(r), 0, -math.cos(r))
end

function turn(e, yaw, rate, dt)
    e.heading = yaw
    e.yaw = e.yaw + clamp(wrap(yaw - e.yaw), -rate * dt, rate * dt)
end

-- Abläufe -----------------------------------------------------------------
-- go(f) startet f nebenher. Darin: wait(sekunden), wait_real(sekunden), wait_for(bedingung, höchstens)
local running = {}
local current = {} -- was `_advance` gerade durchgeht
local frozen = false
local now = { of = nil, guard = nil, failed = nil }
_now = now

local function resume(t, ...)
    local before = now.of
    now.of = t.of
    local ok, kind, arg, arg2 = coroutine.resume(t.co, ...)
    now.of = before
    if not ok then
        -- Wer einen Ablauf beginnt, darf sagen, dass sein Scheitern gerade nichts bedeutet: `t.excuse(t)`
        if t.excuse and t.excuse(t) then
            t.dead = true
            return
        end
        local text = debug.traceback(t.co, tostring(kind))
        if t.of then
            t.dead = true
            now.failed(t.of, t.what or "go", text)
            return
        end
        error(text, 0)
    end
    if coroutine.status(t.co) == "dead" then
        t.dead = true
        return
    end
    t.kind, t.arg, t.arg2 = kind, arg, arg2
end

-- Trifft die Bedingung von `wait_for` zu? Wie oben darf ihr Scheitern nichts bedeuten, dann endet der Ablauf
local function holds(t)
    if not t.excuse and not t.of then return t.arg() end
    local ok, value = pcall(t.arg)
    if ok then return value end
    if t.of then now.failed(t.of, "wait_for", tostring(value)) elseif not t.excuse(t) then error(value, 0) end
    t.dead = true
    return false
end

function go(f, ...)
    local t = { co = coroutine.create(f), of = now.of }
    resume(t, ...)
    if not t.dead then table.insert(running, t) end
    return t
end

function stop(t)
    if t then t.dead = true end
end

-- Alle laufenden Abläufe anhalten, auch die in echter Zeit: für Menüs. Was danach beginnt, läuft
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

-- Wert über Zeit ändern: tween(0.5, function(k) world.fade = k end)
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

-- In jedem Bild ------------------------------------------------------------
-- on_tick(f) läuft vor tick() des Skripts und bekommt (dt, echte Zeit), on_draw(f) nach draw(). Kleines `order` zuerst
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
function on_tick(f, order) return add(ticks, guarded("on_tick", f), order) end
function on_draw(f, order) return add(draws, guarded("on_draw", f), order) end

function _paint()
    for _, e in table.clone(draws) do
        if not e.over then e.f() end
    end
end

function _advance(dt, real)
    now.of = nil
    for _, e in table.clone(ticks) do
        -- Ein anderer kann es gerade eben beendet haben
        if not e.over then e.f(dt, if frozen then 0 else real) end
    end
    local list = running
    running, current = {}, list
    for _, t in list do
        -- Der Ablauf eines Dings (`who`) endet mit ihm
        if t.who and not t.who.alive then t.dead = true end
        local c = t.of and t.of._
        if c and c.over then t.dead = true end
        if not t.dead and not t.held and (not c or c.on) then
            local go_on, value = false, dt
            if t.kind == "time" then
                t.arg -= dt
                go_on = t.arg <= 1e-5
            elseif t.kind == "real" then
                t.arg -= real
                go_on = t.arg <= 1e-5
                value = real
            else
                if t.arg2 then
                    t.arg2 -= dt
                end
                value = holds(t)
                go_on = not t.dead and (value or (t.arg2 and t.arg2 <= 0))
            end
            if go_on then resume(t, value) end
        end
    end
    local new = running
    running, current = {}, {}
    for _, t in list do
        if not t.dead then table.insert(running, t) end
    end
    for _, t in new do
        if not t.dead then table.insert(running, t) end
    end
end

-- Ereignisse --------------------------------------------------------------
-- on("hit", f), on("anim", f), on("done", f), on("step", f) oder eigene Namen mit emit("name", daten)
local listeners = {}

function on(kind, f)
    listeners[kind] = listeners[kind] or {}
    local e = { f = guarded(`on("{kind}")`, f) }
    table.insert(listeners[kind], e)
    return function()
        e.over = true
        local l = listeners[kind]
        local i = table.find(l, e)
        if i then table.remove(l, i) end
    end
end

function _dispatch(kind, e)
    local before = now.of
    now.of = nil
    for _, l in table.clone(listeners[kind] or {}) do
        if not l.over then l.f(e) end
    end
    now.of = before
end

emit = _dispatch

local file = require
function require(name)
    local own = type(name) == "string" and string.match(name, "^components/([%w_]+)$")
    if own and _objects.kind(`game:{own}`) then return file("skald/component").class(own) end
    return file(name)
end
function signal(name, on) file("skald/component").signal(name, on) end

-- Für Testspieler in bots/: Ergebnis melden, beendet `skald test`
-- Das erste Urteil gilt: Ein pass() nach einem fail() im selben Bild macht den Fehler nicht ungeschehen
local function verdict(ok, text) store._test = store._test or { ok = ok, text = text or "" } end
function pass(text) verdict(true, text) end
function fail(text) verdict(false, text) end

-- Szene wechseln mit Blende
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
