-- Verstand einer Figur: eine Liste von Möglichkeiten, von denen jede sagt, wie gern sie jetzt dran wäre. Die beste
-- läuft als Ablauf mit wait(), bis sie fertig ist oder eine andere deutlich besser wird. Jede Wahl wird mit Grund
-- notiert.
local M = { list = {}, by = {}, frame = 0 }
local Mind = {}
Mind.__index = Mind

-- So viel besser muss eine andere sein, damit jemand mitten in etwas aufhört
local STICKY = 0.08
local HISTORY = 16

-- o: { team, senses = {…}, options = {…}, search = 20, every = 0.25, data = {} }
function M.new(e, o)
    if M.by[e.id] then M.drop(e) end
    local me = setmetatable({
        e = e,
        o = o,
        options = o.options or {},
        team = o.team or "",
        level = "calm",
        since = time.now,
        started = time.now,
        data = o.data or {},
        cool = {},
        log = {},
        scores = {},
        path = {},
        foe = nil,
        -- Nicht alle im selben Bild
        next = time.now + rand(0, o.every or 0.25),
    }, Mind)
    local s = table.clone(o.senses or {})
    s.team = me.team
    e:senses(s)
    M.by[e.id] = me
    table.insert(M.list, me)
    return me
end

function M.drop(e)
    local me = M.by[e.id]
    if not me then return end
    me:quit()
    M.by[e.id] = nil
    local i = table.find(M.list, me)
    if i then table.remove(M.list, i) end
    if e.alive then
        e:senses(nil)
        e:halt()
    end
end

function M.of(e) return M.by[e.id] end

-- Wie lange schon in dieser Stimmung
function Mind:mood() return time.now - self.since end

function Mind:set_level(l, why)
    if self.level == l then return end
    local was = self.level
    self.level, self.since = l, time.now
    self:note("mood", l, why or "")
    emit("ai:level", { me = self, who = self.e, level = l, was = was, foe = self.foe and self.foe.who })
end

-- Ruhig, misstrauisch, suchend oder im Kampf? Das folgt allein aus dem, was er weiß.
function Mind:look_around()
    local all = self.e:known()
    local best
    for _, k in all do
        if k.who.alive and not (M.dead and M.dead(k.who)) then
            local d = dist(k.pos, self.e.pos)
            local s = (if k.level == "spotted" then 2 else k.aware) + (if k.seen then 0.5 else 0) - d * 0.02
            -- Beim alten Gegner bleiben, wenn der neue nicht klar wichtiger ist
            if self.foe and self.foe.who == k.who then s += 0.25 end
            if not best or s > best.s then best = { s = s, k = k } end
        else
            self.e:forget(k.who)
        end
    end
    self.foe = best and best.k
    local f = self.foe
    if f and f.level == "spotted" then
        if f.since < (self.o.lose or 3.5) then
            self:set_level("combat", f.how)
        else
            self:set_level("searching", string.format("lost for %.1f s", f.since))
        end
    elseif self.level == "combat" or self.level == "searching" then
        if self.level == "combat" then
            self:set_level("searching", "lost")
        elseif self:mood() > (self.o.search or 20) then
            self:set_level("calm", "gave up")
        end
    elseif f and f.level == "suspicious" then
        self:set_level("suspicious", f.how)
    elseif self.level == "suspicious" and self:mood() > 3 then
        self:set_level("calm", "nothing there")
    end
end

function Mind:note(kind, name, why, score)
    table.insert(self.log, { t = time.now, kind = kind, name = name, why = why, score = score })
    if #self.log > HISTORY then table.remove(self.log, 1) end
end

-- Alle Möglichkeiten einer Ebene befragen
function Mind:rate(list, depth)
    local best, top, why = nil, 0, ""
    for _, o in list do
        local s, r = 0, nil
        if (self.cool[o] or 0) > time.now then
            r = string.format("cooling down for %.1f s", self.cool[o] - time.now)
        else
            s, r = o.want(self)
            s = s or 0
        end
        self.scores[depth .. o.name] = { name = o.name, depth = depth, score = s, why = r or "" }
        local has = s + (if self.path[depth] and self.path[depth].o == o then STICKY else 0)
        if s > 0 and has > top then
            best, top, why = o, has, r or ""
        end
    end
    return best, top, why
end

local function finish(me, depth)
    for k = #me.path, depth, -1 do
        local p = me.path[k]
        me.path[k] = nil
        stop(p.run)
        if p.o.cooldown then me.cool[p.o] = time.now + p.o.cooldown end
        if p.o.exit then p.o.exit(me) end
    end
end

function Mind:quit() finish(self, 1) end
-- Was er gerade tut, von außen nach innen
function Mind:doing()
    local n = {}
    for _, p in self.path do
        table.insert(n, p.o.name)
    end
    return table.concat(n, " > ")
end

function Mind:choose(list, depth)
    local now = self.path[depth]
    -- Was nicht unterbrochen werden darf, läuft zu Ende
    local lock = now and now.run and not now.run.dead and now.o.lock
    if lock and (lock == true or time.now - now.t < lock) then
        return
    end
    if now and now.run and now.run.dead then
        finish(self, depth)
        now = nil
    end
    local o, s, why = self:rate(list, depth)
    if now and now.o == o then
        now.score, now.why = s, why
        if o.options then self:choose(o.options, depth + 1) end
        return
    end
    finish(self, depth)
    if not o then return end
    local p = { o = o, t = time.now, score = s, why = why }
    self.path[depth] = p
    self:note("choice", self:doing(), why, s)
    if o.enter then o.enter(self) end
    if o.run then
        p.run = go(function() o.run(self) end)
        p.run.who = self.e
    end
    if o.options then self:choose(o.options, depth + 1) end
end

function Mind:update(dt)
    if self.f then
        self.f:update(dt, self.foe and self.foe.who)
        if self.f:dead() then
            if not self.gone then
                self.gone = true
                self:quit()
                self.e:halt()
                self:note("mood", "dead", "")
            end
            return
        end
    end
    if self.asleep or time.now < self.next then return end
    -- Weit weg von der Kamera genügt es, seltener nachzudenken
    local far = dist(self.e.pos, cam.pos)
    self.next = time.now + (self.o.every or 0.25) * (if far > 60 then 3 else 1)
    self:look_around()
    self.scores = {}
    self:choose(self.options, 1)
end

function M.update(dt)
    for k = #M.list, 1, -1 do
        local me = M.list[k]
        if me.e.alive then
            me:update(dt)
        else
            me:quit()
            M.by[me.e.id] = nil
            table.remove(M.list, k)
        end
    end
end

-- Wer aus der Welt verschwand, ist kein Gegner mehr, noch bevor die Abläufe dieses Bildes nach seinem Ort fragen
on_tick(function()
    for _, me in M.list do
        if me.foe and not me.foe.who.alive then me.foe = nil end
    end
end, -100)

-- Bausteine für Abläufe ------------------------------------------------------
-- Hingehen und warten. Rückgabe: true, wenn er angekommen ist
function Mind:reach(goal, o, max)
    local e = self.e
    e:go_to(goal, o)
    local t = 0
    while t < (max or 60) do
        t += wait(0)
        local g = e.going
        if g == "there" then return true end
        if g == nil or g == "blocked" or g == "stuck" then return false end
    end
    return false
end

-- Sich hindrehen
function Mind:turn_to(p, rate)
    local e = self.e
    for _ = 1, 240 do
        local w = wrap(yaw_to(e.pos, p) - e.yaw)
        if math.abs(w) < 4 then return end
        turn(e, yaw_to(e.pos, p), (rate or 200) * clamp(math.abs(w) / 40, 0.2, 1), time.dt)
        wait(0)
    end
end

-- Stehen und umherschauen
function Mind:scan(secs)
    local e = self.e
    local t, yaw = 0, e.yaw
    while t < secs do
        e:look(e.pos + dir_of(yaw + rand(-65, 65)) * 6 + v3(0, 1.5, 0))
        local s = math.min(rand(0.9, 1.9), secs - t)
        t += math.max(wait(s), s)
    end
    e:look(nil)
end

-- Für `skald ai`: warum tut er das?
function M.who(name)
    local e = if type(name) == "string" then world:find(name) else name
    local me = e and M.by[e.id]
    if not me then return nil end
    local options, history = {}, {}
    for _, s in me.scores do
        table.insert(options, s)
    end
    table.sort(options, function(a, b)
        if a.depth ~= b.depth then return a.depth < b.depth end
        if a.score ~= b.score then return a.score > b.score end
        return a.name < b.name
    end)
    for _, h in me.log do
        table.insert(history, { ago = time.now - h.t, kind = h.kind, name = h.name, why = h.why, score = h.score })
    end
    local top, f = me.path[1], me.foe
    return {
        name = e.name,
        kind = me.kind or "",
        level = me.level,
        level_for = me:mood(),
        doing = me:doing(),
        why = top and top.why or "",
        going = e.going or "",
        hp = me.f and me.f.hp,
        squad = me.squad and me.squad.name,
        token = me.token,
        foe = f and { name = f.who.name, aware = f.aware, seen = f.seen, since = f.since, how = f.how },
        options = options,
        history = history,
    }
end

return M
