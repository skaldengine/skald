-- Partien: Mannschaften, Runden, Ziele, Punkte, Auferstehen. Beschreibung in docs/en/matches.md
local shooter = require("skald/shooter")
local desc = require("skald/match/desc")
local hues = require("skald/match/hues")
local modes = require("skald/match/modes")
local spawns = require("skald/match/spawns")
local M = { modes = modes, load = desc.load, make = desc.make, check = desc.check, now = nil }
local G = {}
-- game.phase, game.round … stehen im Zustand `game.s`, der ganz aus einfachen Werten besteht
G.__index = function(t, k)
    local f = G[k]
    if f ~= nil then return f end
    local s = rawget(t, "s")
    return s and s[k]
end

local function free_name(g, name)
    local n, k = name, 2
    while true do
        local used = false
        for _, p in g.players do
            used = used or p.name == n
        end
        if not used then return n end
        n = `{name} {k}`
        k += 1
    end
end
M.names = {
    "Ada", "Bo", "Cleo", "Dag", "Edda", "Finn", "Greta", "Hal", "Ines", "Jun", "Kaj", "Lou", "Mara", "Nils", "Oda",
    "Pim",
}

local function read(what)
    if type(what) == "string" then return desc.settle(desc.load(what)) end
    return desc.settle(desc.make("match", what, function(t) error(t, 0) end))
end
local function sets(cfg)
    local out = {}
    for n in cfg.loadouts do
        table.insert(out, n)
    end
    table.sort(out)
    return out
end
-- o: { make = function(p) → Schütze }
function M.new(what, o)
    o = o or {}
    local cfg = read(what)
    local g = setmetatable({ cfg = cfg, players = {}, locals = {}, o = o, deaths = {}, rated = {} }, G)
    g.mode = modes[cfg.mode]
    g.s = {
        phase = "wait", round = 0, clock = 0, score = {}, wins = {}, mode = {}, pings = {}, swapped = false,
        overtime = false, ran = 0, plays = cfg.name,
    }
    g.count = 0
    for _, t in cfg.teams do
        g.s.score[t.name], g.s.wins[t.name] = 0, 0
    end
    if g.mode.setup then g.mode.setup(g) end
    M.now = g
    return g
end

-- Eine andere Partie mit denselben Leuten. Gilt mit dem nächsten `begin`
function G:change(what)
    local c = read(what)
    local same = #c.teams == #self.cfg.teams
    for i, t in c.teams do
        same = same and t.name == self.cfg.teams[i].name
    end
    if not same then error(`match: {self.cfg.name} and {c.name} need the same teams to follow each other`, 0) end
    require("skald/match/thing").clear(self)
    self.cfg, self.mode = c, modes[c.mode]
    self.s.mode, self.s.opened, self.s.ring, self.s.plays = {}, nil, nil, c.name
    for _, p in self.players do
        p.s.carries, p.s.busy = nil, false
        if not c.loadouts[p.loadout] then
            p.loadout, p.fresh = sets(c)[1], true
        end
    end
    if self.mode.setup then self.mode.setup(self) end
end

-- Mannschaften -------------------------------------------------------------
function G:team(name)
    for _, t in self.cfg.teams do
        if t.name == name then return t end
    end
    return nil
end
-- Für wen jemand Punkte macht: seine Mannschaft, oder er selbst
function G:side(p) return if #self.cfg.teams > 0 then p.team else p.key end
function G:color(side)
    local t = self:team(side)
    if t then return hues.of(self.cfg.teams, t) end
    local h = 0
    for i = 1, #side do
        h = (h * 31 + string.byte(side, i)) % 997
    end
    return { 0.5 + 0.4 * math.sin(h), 0.5 + 0.4 * math.sin(h + 2.1), 0.5 + 0.4 * math.sin(h + 4.2) }
end
function G:size(team)
    local n = 0
    for _, p in self.players do
        if p.team == team then n += 1 end
    end
    return n
end
local function smaller(g)
    local best, n
    for _, t in g.cfg.teams do
        local k = g:size(t.name)
        if not n or k < n then
            best, n = t.name, k
        end
    end
    return best or ""
end
function G:of(s)
    for _, p in self.players do
        if p.s == s then return p end
    end
    return nil
end

local function kit(g, p)
    local l = g.cfg.loadouts[p.loadout] or {}
    local out = table.clone(g.cfg.player.stats)
    for k, v in l do
        if k ~= "title" and k ~= "note" then out[k] = v end
    end
    out.team, out.name, out.seed = p.team, p.name, p.seed
    return out
end
-- Figur eines Spielers, wenn das Spiel keine eigene Funktion dafür hat
local function body(g, p)
    local t = g:team(p.team)
    local character = t and t.character or g.cfg.player.character
    if not character or character == "" then
        error("match: no character. Set [player] character in the match file, or pass make = function(p) … end", 0)
    end
    local at = spawns.pick(g, p)
    local e = world:spawn({
        character = character, name = p.name, pos = at.pos, rot = { at.yaw, 0, 0 }, paint = t and t.paint,
        tags = { "match_player" },
    })
    return shooter.new(e, kit(g, p))
end

-- o: { name, team, player, loadout, level }. Für `online`: key, seed, bot = false, e = Figur, die es schon gibt
function G:join(o)
    self.count += 1
    local all = sets(self.cfg)
    local p = {
        key = o.key or `p{self.count}`, seed = o.seed,
        name = free_name(self, o.name or M.names[(self.count - 1) % #M.names + 1]),
        team = o.team or smaller(self), player = o.player or false, kills = 0, deaths = 0, assists = 0, damage = 0,
        points = 0, streak = 0, alive = true, back = 0, n = self.count,
        loadout = o.loadout or all[(self.count - 1) % math.max(#all, 1) + 1],
    }
    table.insert(self.players, p)
    if #self.cfg.teams == 0 then
        p.team = ""
        self.s.score[p.key], self.s.wins[p.key] = self.s.score[p.key] or 0, self.s.wins[p.key] or 0
    end
    if o.e then
        p.s = shooter.new(o.e, kit(self, p))
    else
        p.s = (self.o.make or function(q) return body(self, q) end)(p)
        p.s.held = self.s.phase == "freeze" or self.s.phase == "lobby"
    end
    p.e = p.s.e
    p.s.p, p.worn = p, p.loadout
    if self.mode.once and self.s.phase == "live" and shooter.decides then
        -- Mitten in einer Runde ohne Auferstehen: erst in der nächsten
        p.alive, p.back, p.s.f.hp, p.e.visible, p.e.solid = false, math.huge, 0, false, false
    end
    if o.e then
        self:sits(p)
    elseif not p.player and o.bot ~= false then
        local gunner = require("skald/ai/gunner")
        gunner.goal = M.goal
        p.bot = gunner.new(p.s, { level = o.level, role = o.role })
    else
        require("skald/ai/gunner").notice(p.s)
        self:sits(p)
    end
    emit("match:join", { p = p })
    return p
end
function G:leave(p)
    local i = table.find(self.players, p)
    if not i then return end
    table.remove(self.players, i)
    p.alive = false
    if self.mode.left and shooter.decides then self.mode.left(self, p) end
    if p.bot then require("skald/ai/gunner").remove(p.bot) end
    shooter.remove(p.s)
    if #self.cfg.teams == 0 then
        self.s.score[p.key], self.s.wins[p.key] = nil, nil
    end
    i = table.find(self.locals, p)
    if i then table.remove(self.locals, i) end
    self.me = self.locals[1]
    if shooter.decides and p.e.alive then p.e:remove() end
    emit("match:leave", { p = p })
end
-- Mit Testspielern auffüllen. o: { level } oder { levels = { … } } reihum
function G:fill(o)
    o = o or {}
    local want = self.cfg.size * math.max(#self.cfg.teams, 1)
    while #self.players < want do
        local l = o.levels and o.levels[#self.players % #o.levels + 1] or o.level
        self:join({ level = l })
    end
end
-- Andere Ausrüstung, gilt ab dem nächsten Auferstehen
function G:equip(p, loadout)
    if not self.cfg.loadouts[loadout] then return end
    p.loadout = loadout
    if self.ask then self.ask("kit", loadout) else p.fresh = true end
end
function G:dress(p, loadout)
    p.loadout, p.worn, p.fresh = loadout, loadout, false
    p.s:equip(kit(self, p))
    p.s.kit = kit(self, p)
end

-- Leben und Tod ------------------------------------------------------------
function G:revive(p)
    if not p.e.alive then return end
    if p.fresh then self:dress(p, p.loadout) end
    local at = spawns.pick(self, p)
    p.s:respawn(at.pos, at.yaw)
    p.s.s.shield = if self.s.phase == "freeze" then 0 else self.cfg.shield
    p.alive, p.back, p.s.busy, p.s.held = true, 0, false, table.find({ "freeze", "lobby" }, self.s.phase) ~= nil
    emit("match:spawn", { p = p })
end
local function counts(g) return g.s.phase == "live" end
function G:award(p, points, why)
    if not counts(self) or points == 0 then return end
    local side = if type(p) == "string" then p else self:side(p)
    self.s.score[side] = (self.s.score[side] or 0) + points
    if type(p) == "table" then p.points += points end
    emit("match:score", { team = side, p = if type(p) == "table" then p else nil, points = points, why = why })
end
function G:kill(p, by, ev)
    if not p.alive then return end
    p.alive, p.back = false, self.cfg.respawn
    if self.cfg.respawn < 0 and self.s.phase ~= "warmup" then p.back = math.huge end
    if self.s.phase == "warmup" then p.back = 2 end
    if p.e.alive then table.insert(self.deaths, { pos = p.e.pos, t = time.now, team = p.team }) end
    if #self.deaths > 12 then table.remove(self.deaths, 1) end
    local helped = {}
    for _, a in ev.assists or {} do
        local q = self:of(a)
        if q and q ~= by and self:side(q) ~= self:side(p) then table.insert(helped, q) end
    end
    if counts(self) then
        p.deaths += 1
        p.streak = 0
        if by and by ~= p then
            by.kills += 1
            by.streak += 1
        end
        for _, q in helped do
            q.assists += 1
        end
        if self.mode.kill then self.mode.kill(self, p, by, ev) end
    elseif self.mode.drop then
        self.mode.drop(self, p)
    end
    emit("match:kill", {
        p = p, by = by, assists = helped, weapon = ev.weapon, zone = ev.zone, dist = ev.dist, dir = ev.dir,
    })
end
function G:alive_in(side)
    local n = 0
    for _, p in self.players do
        if p.alive and self:side(p) == side then n += 1 end
    end
    return n
end
function G:sides()
    local out = {}
    if #self.cfg.teams > 0 then
        for _, t in self.cfg.teams do
            table.insert(out, t.name)
        end
    else
        for _, p in self.players do
            table.insert(out, p.key)
        end
    end
    return out
end

require("skald/match/flow")(G, M)
return M
