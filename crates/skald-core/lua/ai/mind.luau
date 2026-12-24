-- Verstand einer Figur: eine Liste von Möglichkeiten, von denen jede sagt, wie gern sie jetzt dran wäre. Die beste
-- läuft als Ablauf mit wait(), bis sie fertig ist oder eine andere deutlich besser wird. Jede Wahl wird mit Grund
-- notiert.
local M = { list = {}, by = {}, begun = {}, left = {} }
local Mind = {}
Mind.__index = Mind

-- So weit weg von jedem Zuschauer genügt es, seltener nachzudenken
local FAR = 60
-- So viel besser muss eine andere sein, damit jemand mitten in etwas aufhört
local STICKY = 0.08
local HISTORY = 16
-- So viele sieht er sich an, wenn er sich für einen Gegner entscheidet
local NEAR = 12
-- So lange nach dem Verschwinden eines Gegners kann ein Ablauf noch mit ihm rechnen
local GONE = 6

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
        -- Hier gehört er hin, wenn nichts anderes gesagt ist
        home = o.home or e.pos,
        home_yaw = e.yaw,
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
    me.senses = s
    M.by[e.id] = me
    table.insert(M.list, me)
    return me
end

function M.drop(e)
    local me = M.by[e.id]
    if not me then return end
    local i = table.find(M.list, me)
    if i then table.remove(M.list, i) end
    M.leave(me)
    if e.alive then
        e:senses(nil)
        e:halt()
    end
end

function M.of(e) return M.by[e.id] end
-- Aufhören: Trupp, Marken und Orte wieder hergeben, siehe `M.left`
function M.leave(me)
    me:quit()
    M.by[me.e.id] = nil
    for _, f in M.left do
        f(me)
    end
end

-- Wie lange schon in dieser Stimmung
function Mind:mood() return time.now - self.since end

function Mind:set_level(l, why)
    if self.level == l then return end
    local was = self.level
    self.level, self.since = l, time.now
    self:note("mood", l, why or "")
    emit("ai:level", { me = self, who = self.e, level = l, was = was, foe = self.foe and self.foe.who })
end

-- Der wichtigste Gegner von diesen. Tote vergisst er
local function pick(self, all)
    local best, here = nil, self.e.pos
    for _, k in all do
        if k.who.alive and not (M.dead and M.dead(k.who)) then
            -- `judge(me, k)`: wie sehr ihn dieser etwas angeht, nil = gar nicht. Vergessen wird er deshalb nicht
            local extra = if self.judge then self.judge(self, k) else 0
            if not extra then continue end
            local d = dist(k.pos, here)
            local s = (if k.level == "spotted" then 2 else k.aware) + (if k.seen then 0.5 else 0) - d * 0.02 + extra
            -- Beim alten Gegner bleiben, wenn der neue nicht klar wichtiger ist
            if self.foe and self.foe.who == k.who then s += 0.25 end
            if not best or s > best.s then best = { s = s, k = k } end
        else
            if not k.who.alive then self.vanished = time.now end
            self.e:forget(k.who)
        end
    end
    return best and best.k
end

-- Ruhig, misstrauisch, suchend oder im Kampf? Das folgt allein aus dem, was er weiß.
function Mind:look_around()
    -- In einer Schlacht kennt er Hunderte. Die besten genügen, dazu der bisherige Gegner
    local all = self.e:known(NEAR)
    local many = #all == NEAR
    if many and self.foe then table.insert(all, self.e:knows(self.foe.who)) end
    self.foe = pick(self, all)
    if many and not self.foe then self.foe = pick(self, self.e:known()) end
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
        self.scores[depth .. o.name] = { name = o.name, depth = depth, score = s, why = r or "", at = o.at }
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

-- Ein Ablauf scheiterte. Verschwand mittendrin, worum es ging, weil seine Zone ging oder ein Skript es entfernte, ist
-- das kein Fehler: Beim nächsten Nachdenken fängt er etwas anderes an
local function excuse(run)
    local me = run.me
    local foe, lead = me.foe, me.lead
    if foe and not foe.who.alive or lead and not lead.alive then me.vanished = time.now end
    return not me.e.alive or time.now - (me.vanished or -GONE) < GONE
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
        p.run.me, p.run.excuse = self, excuse
    end
    if o.options then self:choose(o.options, depth + 1) end
end

-- Kämpfer haben ihr Leben in `f`, alle anderen im Bauteil `health`, wenn sie eins haben
function Mind:dead()
    if self.f then return self.f:dead() end
    return self.life ~= nil and self.life.dead == true
end

function Mind:update(dt)
    local foe = self.foe
    if foe and not foe.who.alive then
        foe, self.foe, self.vanished = nil, nil, time.now
    end
    if self.f then self.f:update(dt, foe and foe.who) end
    if not self.woken then
        -- Beim ersten Mal, wenn alle schon da sind: Sinne einschalten, an einen Spielstand anknüpfen
        self.woken, self.key = true, self.e.key
        self.e:senses(self.senses)
        for _, f in M.begun do
            f(self)
        end
    end
    if self:dead() then
        if not self.gone then
            self.gone = true
            self:quit()
            self.e:halt()
            self:note("mood", "dead", "")
        end
        return
    end
    if self.asleep or time.now < self.next then return end
    self.next = time.now + (self.o.every or 0.25) * (if self.e.watched > FAR then 3 else 1)
    self:look_around()
    if self.each then self.each() end
    -- Wer die Stimmung hört, darf ihn entlassen oder entfernen
    if M.by[self.e.id] ~= self or not self.e.alive then return end
    self.scores = {}
    self:choose(self.options, 1)
end

function M.update(dt)
    -- Wer nur zusieht, denkt nicht: Der Server schickt, was seine Figuren tun
    if not world.decides then return end
    for k = #M.list, 1, -1 do
        -- Ein `on("ai:level", …)` darf auch andere aus der Liste nehmen
        local me = M.list[k]
        if not me then continue end
        if me.e.alive then
            me:update(dt)
        else
            table.remove(M.list, k)
            M.leave(me)
        end
    end
end

-- Wer aus der Welt verschwand, ist kein Gegner mehr, noch bevor die Abläufe dieses Bildes nach seinem Ort fragen.
-- Wer es doch tut, hat ihn sich gemerkt, siehe `excuse`
on_tick(function()
    for _, me in M.list do
        if me.foe and not me.foe.who.alive then me.foe, me.vanished = nil, time.now end
    end
end, -100)

require("skald/ai/acts")(Mind)
return M
