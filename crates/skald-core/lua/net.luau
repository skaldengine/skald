local raw = _net()
local net = {}
local heard = {}
local walk = nil
local kept = {}
local found = nil

local own = {
    join = true,
    leave = true,
    watch = true,
    unwatch = true,
    lost = true,
    back = true,
    player = true,
    state = true,
    field = true,
    closed = true,
    denied = true,
    takeover = true,
    room = true,
    answer = true,
}

local NOTES = 256
local PLAIN = { number = true, string = true, boolean = true, vector = true }

local function copy(from, to, names, deep)
    if not names then
        for k, v in to do
            if PLAIN[type(v)] and from[k] == nil then to[k] = nil end
        end
    end
    local function one(k, v)
        if PLAIN[type(v)] then
            to[k] = v
        elseif deep and type(v) == "table" then
            local into = if type(to[k]) == "table" then to[k] else {}
            copy(v, into, nil, false)
            to[k] = into
        elseif v == nil then
            to[k] = nil
        end
    end
    if names then
        for _, k in names do
            one(k, from[k])
        end
        return
    end
    for k, v in from do
        one(k, v)
    end
end
local function note(k, n)
    local at = k.at[n % NOTES + 1] or { of = {} }
    at.n, k.last = n, n
    copy(k.of, at.of, k.names, true)
    k.at[n % NOTES + 1] = at
end
local function recall(k, n)
    local at = k.at[n % NOTES + 1]
    if at and at.n == n then copy(at.of, k.of, k.names, true) end
end

local function start(e, ...)
    local before = _now.of
    _now.of = e.of
    go(e.f, ...)
    _now.of = before
end

raw:hook(function(name, ...)
    if name == "games" then
        if found then go(found, ...) end
        return
    end
    local list = heard[name]
    if not list then return end
    for _, e in table.clone(list) do
        if table.find(list, e) then start(e, ...) end
    end
end, function(e, p, dt)
    if not walk then return end
    local k = not raw.server and kept[e]
    if not k then return walk(e, p.input, dt, p) end
    local n = p.input.n
    if raw.again and n <= k.last then recall(k, n - 1) end
    walk(e, p.input, dt, p)
    note(k, n)
end)

function net.on(name, f)
    if not own[name] then raw:knows(name) end
    heard[name] = heard[name] or {}
    local e = { f = f, of = _now.of }
    table.insert(heard[name], e)
    local function off()
        local i = table.find(heard[name], e)
        if i then table.remove(heard[name], i) end
    end
    return if e.of then _now.own(e.of, off) else off
end

function net.move(f)
    walk = f
    raw:moves(f ~= nil)
end
function net.keep(e, t)
    for old in kept do
        if not old.alive then kept[old] = nil end
    end
    kept[e] = { of = t, names = t.kept, at = {}, last = -1 }
    return t
end
function net.send(name, ...) raw:send(name, ...) end
function net.send_as(p, name, ...) raw:send_as(p, name, ...) end
function net.send_to(p, name, ...) raw:send_to(p, name, ...) end
function net.send_near(pos, metres, name, ...) raw:send_near(pos, metres, name, ...) end
function net.player(e) return raw:player(e) end
function net.rewind(p, f) return raw:rewind(p, f) end
function net.reveal(e, secs, whom) raw:reveal(e, secs or 1, whom) end
function net.known_to(e) return raw:known_to(e) end
function net.knows(p, e) return raw:knows_of(p, e) end
function net.see(metres) raw:see(metres) end
function net.ray(from, dir, metres, without) return raw:ray(from, dir, metres, without) end
function net.talk(on) raw:talk(on and true or false) end
function net.voice_to(who) raw:voice_to(who) end
function net.stats(p) return raw:stats(p) end

function net.kick(p, why, o) raw:kick(p, why, o and o.ban) end
function net.pardon() raw:pardon() end
function net.command(text) raw:command(text) end
function net.add_bot(name) return raw:bot(name) end
function net.host(o) raw:host(o) end
function net.describe(o) raw:describe(o) end
function net.join(address, o) raw:join(address, o) end
function net.leave() raw:leave() end
function net.person(n, o) return raw:person(n, o) end
function net.person_leaves(n) raw:person_leaves(n) end
function net.hands() return raw:hands() end
function net.invite() return raw:invite() end

function net.find(f)
    found = f
    raw:find(f ~= nil)
end

local later = {}

on_tick(function(dt)
    if #later == 0 then return end
    local due = {}
    for i = #later, 1, -1 do
        local e = later[i]
        e.left -= dt
        if e.left <= 1e-5 then
            table.remove(later, i)
            table.insert(due, 1, e)
        end
    end
    for _, e in due do
        if not e.off and not (e.of and e.of._.over) then start(e) end
    end
end, -1)

function net.after(seconds, f)
    local e = { left = seconds, f = f, of = _now.of }
    table.insert(later, e)
    return function()
        e.off = true
        local i = table.find(later, e)
        if i then table.remove(later, i) end
    end
end

return setmetatable(net, {
    __index = function(_, k) return raw[k] end,
    __newindex = function(_, k) error("net." .. tostring(k) .. " cannot be set", 2) end,
})
