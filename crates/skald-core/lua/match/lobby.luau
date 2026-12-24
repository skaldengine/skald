-- Vorraum: Vor der ersten Partie und zwischen zweien sagen alle, ob sie bereit sind, und stimmen ab, was als Nächstes
-- gespielt wird. Der Stand liegt in `game.s.lobby`: { ready, votes, maps, least, runs }, damit ihn jeder sieht.
-- Entschieden wird nur auf dem Server. Beschreibung in docs/en/matches.md#a-waiting-room
local net = require("skald/net")
local match = require("skald/match")
local keys = require("skald/shooter/keys")
local L = {}
local DEFAULT = {
    -- Sekunden, sobald mehr als die Hälfte bereit ist, und wenn alle es sind
    secs = 20, all = 3,
    -- So viele Menschen braucht es. Länger als `wait` wartet niemand auf die anderen, 0 = doch
    least = 1, wait = 90,
    -- Partien auf anderen Karten: { scene, match, title }
    maps = {},
}
keys.names.ready = { "ready", "menu_ok" }
local game, opts, run, want
-- Was zur Wahl steht: { at } = Partie aus der Reihe, { scene, match } = andere Szene
local list = {}

local function known(what, all, x)
    for k in x do
        if all[k] == nil then error(`online.new: lobby{what} has no key '{k}'`, 0) end
    end
end
-- Titel und Spielart einer Partie, so weit sie sich lesen lassen
local function label(what)
    local ok, c = true, what
    if type(what) == "string" then
        ok, c = pcall(match.load, what)
    end
    if not ok then return tostring(what), "" end
    local m = match.modes[c.mode or "deathmatch"]
    return c.title or "Match", type(m) == "table" and m.title or ""
end
function L.setup(g, o, turns, go)
    if type(o) ~= "table" then o = {} end
    known("", DEFAULT, o)
    opts = table.clone(DEFAULT)
    for k, v in o do
        opts[k] = v
    end
    game, run, list = g, go, {}
    for i, what in turns do
        local title, note = label(what)
        table.insert(list, { at = i, title = title, note = note })
    end
    for _, x in opts.maps do
        known(".maps", { scene = "", match = "", title = "" }, x)
        if not x.scene then error("online.new: every entry of lobby.maps needs a scene", 0) end
        -- Die eigene Szene steht schon in der Reihe
        if x.scene == world.scene then continue end
        local title, note = x.scene, ""
        if x.match then title, note = label(x.match) end
        table.insert(list, { scene = x.scene, match = x.match, title = x.title or title, note = note })
    end
end
-- Alle hinein. `at`: Was gespielt wird, wenn niemand abstimmt
function L.open(at)
    local maps = {}
    for i, x in list do
        maps[i] = { title = x.title, note = x.note }
    end
    want = nil
    game.s.lobby = { ready = {}, votes = {}, maps = maps, least = opts.least, runs = false, next = at }
    game:gather()
end

local function person(p) return not (p.bot or p.machine) end
L.person = person
-- Wer da ist und zählt: Menschen, deren Leitung steht
function L.people(g)
    local out = {}
    for _, p in g.players do
        if person(p) and not (p.net and not p.net.here) then table.insert(out, p) end
    end
    return out
end
local function choose()
    local l = game.s.lobby
    local n, most, first = {}, 0, {}
    for _, i in l.votes do
        n[i] = (n[i] or 0) + 1
        most = math.max(most, n[i])
    end
    if most == 0 then return list[l.next] or list[1] end
    for i = 1, #list do
        if n[i] == most then table.insert(first, i) end
    end
    return list[first[math.random(#first)]]
end
local function leave()
    local x = choose()
    game.s.lobby = nil
    if x.scene then
        store.match_next = { scene = x.scene, match = x.match }
        -- Bis die neue Szene steht, bleibt hier alles, wie es ist
        want = "gone"
        world:load(x.scene)
        return
    end
    run(x.at)
end
-- Nach `game:update`, wo entschieden wird
function L.step()
    local s = game and game.s
    local l = s and s.lobby
    if not l or s.phase ~= "lobby" or want == "gone" then return end
    local ready, all = 0, L.people(game)
    local here = {}
    for _, p in all do
        here[p.key] = true
        if l.ready[p.key] then ready += 1 end
    end
    for _, t in { l.ready, l.votes } do
        for k in t do
            if not here[k] then t[k] = nil end
        end
    end
    local now = math.huge
    if #all >= math.max(l.least, 1) then
        if opts.wait > 0 then now = opts.wait end
        if ready * 2 > #all then now = math.min(now, opts.secs) end
        if ready == #all then now = math.min(now, opts.all) end
    elseif #all == 0 and game.viewer then
        -- Hier sieht nur jemand zu
        now = opts.secs
    end
    if now ~= want then
        -- Kürzer: gleich. Länger, weil jemand zurücknimmt: von vorn
        s.clock = if want and now < want then math.min(s.clock, now) else now
        want = now
    end
    l.runs = now < math.huge
    if s.clock <= 0 then leave() end
end

-- Was jemand will -------------------------------------------------------------
function L.ready(p, on)
    local l = game and game.s.lobby
    if l and p then l.ready[p.key] = if on then true else nil end
end
function L.vote(p, i)
    local l = game and game.s.lobby
    if l and p and l.maps[i] then l.votes[p.key] = i end
end
local function from(f)
    return function(p, x)
        if not net.server or not game then return end
        for _, q in game.players do
            if q.net == p then f(q, x) end
        end
    end
end
net.on("match_ready", from(L.ready))
net.on("match_vote", from(L.vote))

-- Tasten aller, die hier sitzen, auf jeder Maschine
local opened
function L.hands(g)
    local l = g.s.lobby
    if g.s.phase ~= "lobby" or not l then
        opened = nil
        return
    end
    -- Die Taste, mit der jemand im Menü eine Partie eröffnet hat, sagt noch nicht, dass er bereit ist
    opened = opened or time.now
    if time.now - opened < 0.4 then return end
    for _, p in g.locals do
        local i = p.s.seat and p.s.seat.input or input
        if keys.pressed(i, "ready") then g:ready(not l.ready[p.key], p) end
        local step = (if keys.pressed(i, "menu_right") then 1 else 0) - (if keys.pressed(i, "menu_left") then 1 else 0)
        if step ~= 0 and #l.maps > 1 then
            local at = l.votes[p.key] or (if step > 0 then l.next - 1 else l.next + 1)
            g:vote((at - 1 + step) % #l.maps + 1, p)
        end
    end
end

return L
