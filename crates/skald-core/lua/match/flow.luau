-- Ablauf einer Partie: Aufwärmen, Stillstand, Runde, Pause, Ende. Dazu Zeichen für die eigenen Leute.
local shooter = require("skald/shooter")
local ride = require("skald/shooter/ride")
local bounds = require("skald/match/bounds")
local ring = require("skald/match/ring")
local loot = require("skald/match/loot")

return function(G, M)
    local function go(g, phase, secs)
        local was = g.s.phase
        g.s.phase, g.s.clock = phase, secs
        emit("match:phase", { phase = phase, was = was, round = g.s.round })
    end
    local function open(g)
        if g.mode.begin then g.mode.begin(g) end
        ring.begin(g)
        loot.begin(g)
        g.s.opened = true
    end
    local function new_round(g)
        local s, c = g.s, g.cfg
        s.round += 1
        s.overtime = false
        s.swapped = c.swap > 0 and math.floor((s.round - 1) / c.swap) % 2 == 1
        for side in s.score do
            s.score[side] = 0
        end
        g.deaths = {}
        ride.reset()
        open(g)
        go(g, "freeze", c.freeze)
        for _, p in g.players do
            g:revive(p)
            p.s.held = c.freeze > 0
        end
    end
    -- Nach einem Wechsel der Partie gibt es ihre Zonen und Fahnen erst mit dem nächsten `begin`
    function G:opened() return self.mode.begin == nil or self.s.opened == true end
    -- In den Vorraum: alle stehen an ihrem Platz und warten, siehe `lobby`
    function G:gather()
        self.s.honours = nil
        loot.clear(self)
        go(self, "lobby", math.huge)
        for _, p in self.players do
            self:revive(p)
            p.s.held = true
        end
    end
    -- `p`: Wer vor diesem Bildschirm, ohne Angabe der erste
    function G:ready(on, p)
        if self.ask then return self.ask("ready", on) end
        require("skald/match/lobby").ready(p or self.me, on)
    end
    function G:vote(i, p)
        if self.ask then return self.ask("vote", i) end
        require("skald/match/lobby").vote(p or self.me, i)
    end
    -- Auch nach dem Ende einer Partie: fängt mit denselben Leuten von vorn an
    function G:begin()
        self:prune()
        local s = self.s
        s.round, s.winner, s.why, s.swapped, s.pings, s.lobby = 0, nil, nil, false, {}, nil
        for side in s.score do
            s.score[side], s.wins[side] = 0, 0
        end
        for _, p in self.players do
            p.kills, p.deaths, p.assists, p.damage, p.points, p.streak = 0, 0, 0, 0, 0, 0
        end
        if self.cfg.warmup > 0 then
            -- Auch beim Aufwärmen gibt es schon Zonen und Fahnen, nur zählen sie nicht
            open(self)
            go(self, "warmup", self.cfg.warmup)
            for _, p in self.players do
                self:revive(p)
                p.s.held = false
            end
        else
            new_round(self)
        end
    end
    -- Der wievielte seiner Seite, ab 1. So teilen sich Testspieler Aufgaben, auf beiden Seiten gleich
    function G:rank(p)
        local n = 1
        for _, q in self.players do
            if q == p then return n end
            if q.team == p.team then n += 1 end
        end
        return n
    end
    -- Eine Seite gewinnt die Runde, nil = unentschieden
    function G:win(side, why)
        local s, c = self.s, self.cfg
        if s.phase ~= "live" then return end
        if side then s.wins[side] = (s.wins[side] or 0) + 1 end
        local over = side ~= nil and s.wins[side] >= c.rounds
        s.winner, s.why = side, why
        go(self, if over then "over" else "after", if over and c.ending >= 0 then c.ending else c.pause)
        emit("match:win", { team = side, why = why, over = over })
    end
    -- Wer vorn liegt, nil bei Gleichstand
    function G:leader()
        local best, n, tie
        for _, side in self:sides() do
            local k = self.s.score[side] or 0
            if not n or k > n then
                best, n, tie = side, k, false
            elseif k == n then
                tie = true
            end
        end
        return if tie then nil else best
    end
    local function live(g, dt)
        local s, c = g.s, g.cfg
        if g.mode.tick and g:opened() then g.mode.tick(g, dt) end
        if s.phase ~= "live" then return end
        if c.score > 0 then
            for _, side in g:sides() do
                if (s.score[side] or 0) >= c.score then return g:win(side, "score") end
            end
        end
        if s.overtime then
            local first = g:leader()
            if first then g:win(first, "overtime") end
        elseif c.time > 0 and s.clock <= 0 then
            local first
            if g.mode.time then first = g.mode.time(g) else first = g:leader() end
            -- false: Die Spielart ist noch nicht fertig
            if first == false then return end
            if first == nil and c.overtime and not g.mode.once then
                s.overtime = true
                emit("match:phase", { phase = "overtime", was = "live", round = s.round })
            else
                g:win(first, "time")
            end
        end
    end
    -- Jemand spielt ab jetzt für die andere Mannschaft. Falsch, wenn das gerade nicht geht
    function G:switch(p, team) return require("skald/match/crew").switch(self, p, team) end
    -- Wessen Figur verschwunden ist, der spielt nicht mehr mit. Erst danach darf jemand fragen, wo er steht
    function G:prune()
        for i = #self.players, 1, -1 do
            local p = self.players[i]
            if p and not p.e.alive then self:leave(p) end
        end
    end
    function G:update(dt)
        local s = self.s
        self:prune()
        if dt <= 0 or s.phase == "wait" then return end
        s.ran += dt
        s.clock = if s.phase == "live" and self.cfg.time <= 0 then s.clock + dt else math.max(0, s.clock - dt)
        for i = #s.pings, 1, -1 do
            if time.now > s.pings[i].till then table.remove(s.pings, i) end
        end
        if s.phase == "warmup" or s.phase == "live" then
            for _, p in self.players do
                if not p.alive then
                    p.back -= dt
                    if p.back <= 0 then self:revive(p) end
                end
            end
        end
        if s.phase == "warmup" and s.clock <= 0 then
            new_round(self)
        elseif s.phase == "freeze" and s.clock <= 0 then
            for _, p in self.players do
                p.s.held = false
            end
            go(self, "live", self.cfg.time)
        elseif s.phase == "live" then
            live(self, dt)
        elseif s.phase == "after" and s.clock <= 0 then
            new_round(self)
        end
        bounds.step(self, dt)
        ring.step(self, dt)
        loot.step(self, dt)
        if self.mode.show and s.phase ~= "live" then self.mode.show(self) end
        if self.eyes then self.eyes.update(self, dt) end
    end

    -- Zeichen: "go", "danger", "enemy", "item"
    function G:ping(p, pos, kind)
        if self.ask then return self.ask("ping", pos, kind or "go") end
        local s = self.s
        local mine = 0
        for i = #s.pings, 1, -1 do
            if s.pings[i].by == p.key then
                mine += 1
                if mine >= 2 then table.remove(s.pings, i) end
            end
        end
        table.insert(s.pings, {
            by = p.key, team = p.team, pos = pos, kind = kind or "go", till = time.now + 7, at = time.now,
        })
        emit("match:ping", { p = p, pos = pos, kind = kind or "go" })
    end
    -- Was der Spieler anvisiert, wird zum Zeichen: Gegner, Ding am Boden oder Stelle
    function G:point(p)
        local s = p.s
        local cam = s.seat and s.seat.cam or cam
        local from, dir = cam.pos, vector.normalize(cam.target - cam.pos)
        local h = world:shoot({
            from = from, dir = dir, range = 120, by = s.e, skip = ride.skip(s), width = 0.3,
        })[1]
        if not h then return end
        local t = h.zone and shooter.of(h.entity)
        local kind = if t and not t:dead() and (t.team ~= p.team or p.team == "") then "enemy" else "go"
        if kind == "go" and loot.around(self, h.pos, 0.8)[1] then kind = "item" end
        self:ping(p, h.pos, kind)
        if kind == "enemy" then
            for _, q in self.players do
                if q.bot and q.team == p.team and q.alive then q.e:tell(t.e, t.e.pos, 0.8) end
            end
        end
    end

    -- Ziel eines Testspielers: erst ein frisches Zeichen eines Menschen, dann das der Spielart
    local function goal(g, p)
        for _, x in g.s.pings do
            if x.kind == "go" and x.team == p.team and p.team ~= "" and time.now - x.at < 6 then
                local near = true
                for _, q in g.players do
                    if q.bot and q ~= p and q.alive and q.team == p.team and not q.s.carries then
                        near = near and dist(q.e.pos, x.pos) >= dist(p.e.pos, x.pos)
                    end
                end
                if near and not p.s.carries then return { pos = x.pos, radius = 2.5, why = "asked to go there" } end
            end
        end
        local mode = g:opened() and g.mode.goal
        return loot.goal(g, p) or mode and mode(g, p) or M.search(g, p)
    end
    function M.goal(b)
        local g, p = M.now, b.s.p
        if not g or not p or not p.alive then return nil end
        return bounds.keep(g, p, ring.keep(g, p, goal(g, p)))
    end
    -- Ohne Ziel: ungefähr dorthin, wo Gegner sind, damit Runden nicht im Suchen enden
    function M.search(g, p)
        if not p.seek or time.now > p.seek.till or dist(p.seek.pos, p.e.pos) < 3 then
            local foes = {}
            for _, q in g.players do
                if q.alive and g:side(q) ~= g:side(p) then table.insert(foes, q) end
            end
            if #foes == 0 then return nil end
            local q = foes[math.random(#foes)].e.pos + v3(rand(-7, 7), 0, rand(-7, 7))
            q = nav.ready and nav:spot(q) or q
            p.seek = { pos = q, till = time.now + rand(5, 9) }
        end
        return { pos = p.seek.pos, radius = 2, why = "looks for a fight" }
    end

    -- Wer nur zusieht, zählt nicht mit
    on("down", function(ev)
        local g = shooter.decides and M.now
        local p = g and ev.s and g:of(ev.s)
        if p then g:kill(p, ev.by and g:of(ev.by), ev) end
    end)
    on("hurt", function(ev)
        local g = shooter.decides and M.now
        local by = g and g.s.phase == "live" and ev.s and ev.by and ev.by ~= ev.s and g:of(ev.by)
        if by then by.damage += ev.amount + (ev.armour or 0) end
    end)
    -- Auch Kämpfer ohne Schusswaffen können mitspielen
    on("death", function(ev)
        local g = shooter.decides and M.now
        if not g or shooter.of(ev.f.e) then return end
        for _, p in g.players do
            if p.e == ev.f.e then
                local by
                for _, q in g.players do
                    if ev.by and q.e == ev.by.e then by = q end
                end
                g:kill(p, by, { weapon = "", dist = by and by.e.alive and p.e.alive and dist(by.e.pos, p.e.pos) or 0 })
            end
        end
    end)
    -- Wer vor diesem Bildschirm sitzt: `locals`, der erste davon ist `me`
    function G:sits(p)
        if not p.player then return end
        table.insert(self.locals, p)
        self.me = self.locals[1]
    end
    loot.setup(G)
    function G:draw()
        require("skald/match/board").draw(self)
    end
    -- Zuschauen: einem anderen oder frei, siehe `replay`
    function G:watch(p) require("skald/match/replay").watch(self, p) end
end
