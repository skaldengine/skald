-- Orte, an denen man etwas tun kann: sitzen, arbeiten, reden, Wache stehen. Sie stehen als [[nav.spot]] in der Szene.
-- Wer einen benutzt, belegt einen Platz daran, bis er geht.
local M = { list = nil, hour = 12, day = 0 }

local function load()
    if not M.list then
        M.list = {}
        if nav.ready then
            for _, s in nav:spots() do
                M.add(s)
            end
        end
    end
    return M.list
end

-- s = { kind, pos, yaw, clip, places, ring, stay = {von, bis}, tags, use = function(me, spot) }
function M.add(s)
    M.list = M.list or {}
    s.places, s.ring = s.places or 1, s.ring or 0
    s.stay = s.stay or { 6, 16 }
    s.used = {}
    table.insert(M.list, s)
    return s
end

-- Platz k im Kreis um den Ort, das Gesicht zur Mitte
function M.seat(s, k)
    if s.ring <= 0 then return s.pos, s.yaw or 0 end
    local a = (s.yaw or 0) + (k - 1) * 360 / s.places
    return s.pos + dir_of(a) * s.ring, a + 180
end

local function free(s, me)
    for k = 1, s.places do
        local u = s.used[k]
        if not u or u == me or not u.e.alive or u.gone then return k end
    end
    return nil
end

-- Nächster freier Ort dieser Art, nil = jeder Art. Der zuletzt benutzte kommt hinten dran. good(s): Taugt er?
function M.find(me, kind, far, good)
    local best, score
    for _, s in load() do
        local fits = kind == nil or s.kind == kind or s.name == kind
        if fits and free(s, me) and (not good or good(s)) then
            local d = dist(s.pos, me.e.pos)
            if s == me.last_spot then d += 25 end
            -- Zu zweit redet es sich besser
            local mates = 0
            for _, u in s.used do
                if u ~= me then mates += 1 end
            end
            if s.places > 1 and mates > 0 then d -= 12 end
            if d < (far or 80) and (not score or d < score) then
                best, score = s, d
            end
        end
    end
    return best
end

-- Der Ort mit diesem Namen
function M.named(name)
    for _, s in load() do
        if s.name == name then return s end
    end
    return nil
end

-- Steht ein Dach darüber? Dächer laufen nicht weg, aber manches kommt erst mit seiner Zone
function M.roofed(s)
    if not s.roof and time.now >= (s.looked or 0) then
        s.roof, s.looked = not nav:sees(s.pos + UP * 1.9, s.pos + UP * 30), time.now + 30
    end
    return s.roof
end

function M.leave(me)
    local c = me.claim
    if c then
        me.claim = nil
        if c.s.used[c.k] == me then c.s.used[c.k] = nil end
    end
    local s = me.at_spot
    if s then
        me.at_spot = nil
        emit("ai:spot", { me = me, who = me.e, spot = s, on = false })
        if me.e.alive and not me.gone then
            me.e:stop(0.4)
            me.e:look(nil)
        end
    end
end

-- Hingehen, hinsetzen, bleiben. Läuft in einem Ablauf. true, wenn alles klappte. o.use: was er dort tut. o.keep: So
-- lange das true ergibt, bleibt er, statt so lange, wie der Ort es sagt
function M.use(me, s, o)
    o = o or {}
    local k = free(s, me)
    if not k then return false end
    M.leave(me)
    s.used[k] = me
    me.claim = { s = s, k = k }
    local pos, yaw = M.seat(s, k)
    if not me:reach(pos, { speed = o.speed or 1.3, yaw = yaw, near = 0.12, hold = true }, 90) then
        me.last_spot = s
        M.leave(me)
        return false
    end
    -- Wer unterwegs aufgehalten wurde, geht danach weiter dorthin
    me.at_spot, me.last_spot = s, s
    emit("ai:spot", { me = me, who = me.e, spot = s, on = true })
    for _ = 1, 90 do
        if math.abs(wrap(yaw - me.e.yaw)) < 6 then break end
        wait(0)
    end
    if s.clip and s.clip ~= "" then me.e:play(s.clip, { fade = 0.5, hold = true }) end
    local use = o.use or s.use
    if use then
        use(me, s)
    else
        local stay = rand(o.stay and o.stay[1] or s.stay[1], o.stay and o.stay[2] or s.stay[2])
        local till = time.now + stay
        while true do
            if o.keep then
                if not o.keep() then break end
            elseif time.now >= till then
                break
            end
            -- Beim Reden den ansehen, der gegenüber steht
            if s.places > 1 then
                local other
                for _, u in s.used do
                    if u ~= me and u.at_spot == s then other = u end
                end
                me.e:look(other and other.e)
            end
            wait(1)
        end
    end
    M.leave(me)
    return true
end

-- Tageslauf: plan = { { 6, "work" }, { 12, "talk" }, { 21, "sleep", "bed_3" } }. Welche Art von Ort gilt jetzt, welcher
-- Ort gehört ihm allein, welcher Eintrag ist es? late: So viele Stunden später fängt dieser an
function M.now(plan, late)
    local best, hour = plan[#plan], (M.hour - (late or 0)) % 24
    for _, p in plan do
        if p[1] <= hour then best = p end
    end
    return best[2], best[3], best
end

-- Uhr weiterdrehen: `day` ist die Länge eines Tages in Sekunden, 0 = die Zeit steht oder ein Skript stellt sie
function M.update(dt)
    if M.day > 0 then M.hour = (M.hour + dt * 24 / M.day) % 24 end
end

return M
