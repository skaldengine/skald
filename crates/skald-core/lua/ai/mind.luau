-- Verstand einer Figur: eine Liste von Möglichkeiten, von denen jede sagt, wie gern sie jetzt dran wäre. Die beste
-- läuft als Ablauf mit wait(), bis sie fertig ist oder eine andere deutlich besser wird. Jede Wahl wird mit Grund
-- notiert.
local M = { list = {}, by = {}, begun = {}, left = {} }
local Mind = {}
Mind.__index = Mind

-- Weiter als FAR von jedem Zuschauer denkt jeder seltener nach. Solange nichts los ist, wird es schon ab NEAR_BY
-- allmählich weniger, höchstens CALM mal so selten
local FAR, NEAR_BY, CALM = 60, 30, 6
-- So viel besser muss eine andere sein, damit jemand mitten in etwas aufhört
local STICKY = 0.08
local HISTORY = 16
-- So lange nach dem Verschwinden eines Gegners kann ein Ablauf noch mit ihm rechnen
local GONE = 6

-- Wie viel gerade gedacht wird: in dieser Sekunde, und in der letzten ganzen. Für `skald ai load`
local second = { at = 0, thinks = 0, seeks = 0, waits = 0 }
M.load = second
local function count(what)
    if time.now - second.at >= 1 then
        M.load, second = second, { at = time.now, thinks = 0, seeks = 0, waits = 0 }
    end
    second[what] += 1
end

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
        turn = 0,
        slow = 1,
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
        -- Derselbe Eintrag wie beim letzten Mal, sonst entstünden bei Hunderten in jeder Sekunde Tausende
        local e = self.scores[o]
        if not e then
            e = { name = o.name, depth = depth }
            self.scores[o] = e
        end
        e.score, e.why, e.at, e.turn = s, r or "", o.at, self.turn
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
        -- Wo er hinwollte, ist wieder frei
        me.taken = nil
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

-- So viel seltener als sonst denkt er gerade nach
local function pace(me)
    local d = me.e.watched
    if me.level == "calm" then return clamp(1 + (d - NEAR_BY) / 15, 1, CALM) end
    return if d > FAR then 3 else 1
end

function Mind:update(dt)
    local foe = self.foe
    if foe and not foe.who.alive then
        foe, self.foe, self.vanished = nil, nil, time.now
    end
    local f = self.f
    if f then
        -- Wer nur dasteht und unverletzt ist, braucht das nicht: Es läuft in jedem Bild für jeden
        if f.act or f.invuln > 0 or f.poise ~= f.max_poise or f.shown ~= f.hp then
            f:update(dt, foe and foe.who)
        else
            f.t += dt
        end
    end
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
    count("thinks")
    self.slow = pace(self)
    self.pause = (self.o.every or 0.25) * self.slow
    self.next = time.now + self.pause
    self:look_around()
    if self.each then self.each() end
    -- Wer die Stimmung hört, darf ihn entlassen oder entfernen
    if M.by[self.e.id] ~= self or not self.e.alive then return end
    self.turn += 1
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

-- Wer fast nie nachdenkt, soll trotzdem gleich merken, dass jemand kommt. Im Kampf weiß er es längst, dort verliert und
-- sieht er seinen Gegner immer wieder
for _, name in { "suspicious", "spotted" } do
    on(name, function(ev)
        local me = M.by[ev.who.id]
        if me and me.slow > 1 and me.level ~= "combat" then me.next = time.now end
    end)
end

require("skald/ai/mood")(Mind, M)
require("skald/ai/acts")(Mind, count)
return M
