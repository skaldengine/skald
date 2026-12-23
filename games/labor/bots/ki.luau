-- scene: ki
-- time: 420
-- Bot for `skald test`: gets the seal through the ditch and the breach without being seen, then walks into the light
-- and fights: it waits for a blow, dodges it and strikes back. Fails if somebody notices the thief, if nobody defends
-- the fort, or if more than two strike at once.
local combat = require("skald/combat")
local ai = require("skald/ai")
local HIN = {
    v3(24, 0, 37),
    v3(34, 0, 28),
    v3(34, 0, 12),
    v3(27, 0, 0),
    v3(22.6, 0, -3.4),
    v3(17.5, 0, -4.1),
    v3(15.2, 0, -4.4),
    v3(12.3, 0, -10.2),
}
local BRESCHE = 6
local k, way, i, last, waiting = 1, nil, 1, 0, true
local phase, since, fought = "sneak", 0, 0

-- Den Wegen des Netzes folgen, die Eingabe ist relativ zur Kamera
local function steer(hero, goal)
    if not way or time.now - last > 0.7 then
        last = time.now
        local p = nav:path(hero.pos, goal)
        way, i = p and p.points or { goal }, 1
    end
    while way[i + 1] and dist(way[i], hero.pos) < 0.45 do
        i += 1
    end
    local to = flat(way[i] - hero.pos)
    if vector.magnitude(to) < 0.05 then return { x = 0, y = 0 } end
    local d, ahead = vector.normalize(to), vector.normalize(flat(cam.target - cam.pos))
    return { x = vector.dot(d, vector.cross(ahead, UP)), y = vector.dot(d, ahead) }
end
-- Wer seine Runde geht, ist in den nächsten Sekunden vorherzusehen: { { Ort, Richtung, wann } … }, je halbe Sekunde.
-- An jeder Ecke steht er so kurz wie erlaubt, danach kommt er der Gefahr am schnellsten näher
local function ahead(me, secs)
    local out, at, t = {}, me.e.pos, 0
    local leg = me.data.leg
    if not me.route or not leg then return { { at, dir_of(me.e.yaw), 0 } } end
    while t < secs do
        local to = me.route[leg]
        local way = to - at
        local d = vector.magnitude(way)
        local dir = if d > 0.1 then vector.normalize(way) else dir_of(me.e.yaw)
        for k = 0, math.ceil(d / 0.62) do
            table.insert(out, { at + dir * math.min(k * 0.62, d), dir, t + k * 0.5 })
        end
        t += d / 1.25
        for k = 0, 3 do
            table.insert(out, { to, dir, t + k * 0.5 })
        end
        at, t, leg = to, t + 1.5, leg % #me.route + 1
    end
    return out
end
-- Wo der Dieb nach t Sekunden ist, wenn er jetzt losschleicht
local function thief(pos, t)
    local left = t * 1.15
    for i = BRESCHE, #HIN do
        local d = dist(flat(pos), flat(HIN[i]))
        if left < d then return pos + vector.normalize(flat(HIN[i] - pos)) * left end
        pos, left = HIN[i], left - d
    end
    return pos
end
-- Vor der Bresche warten, bis auf dem ganzen Weg zum Siegel niemand nah ist, der hinsieht
local function clear(hero)
    local way = 0
    for i = BRESCHE, #HIN do
        way += dist(if i == BRESCHE then hero.pos else HIN[i - 1], HIN[i])
    end
    local secs = way / 1.15
    for _, me in ai.list do
        if me.kind ~= "guard" then continue end
        if me.level ~= "calm" then return false end
        for _, a in ahead(me, secs) do
            if a[3] > secs then break end
            local p = thief(hero.pos, a[3])
            local to = flat(p - a[1])
            local d = vector.magnitude(to)
            -- Von hinten kommt man bis auf ein paar Schritte heran. Am Siegel brennt Licht, dort sieht man ihn weiter
            local behind = d > 0.1 and vector.dot(to / d, a[2]) < -0.7
            local far = if behind then 3.5 elseif p.z < -6 then 13 else 9
            if d < far then return false end
        end
    end
    return true
end

-- Wer hat ihn wie oft und wie schwer getroffen? Steht dabei, wenn er stirbt
local wounds = {}
on("damage", function(ev)
    if not ev.by or ev.f.e ~= world:find("hero") then return end
    local w = wounds[ev.by.e.name] or { 0, 0 }
    wounds[ev.by.e.name] = { w[1] + 1, w[2] + ev.amount }
end)
local function harm()
    local out = {}
    for name, w in wounds do
        table.insert(out, `{name} {w[1]} times for {w[2]}`)
    end
    table.sort(out)
    return table.concat(out, ", ")
end
-- Sekunden, bis sein Schlag wehtut: Das sagt die Marke `an` in seiner Animation. nil: Er schlägt gerade nicht zu
local marks = {}
local function lands(m)
    local clip = m.e.clip
    if not clip or m.f.state ~= "angriff" or m.f.free then return nil end
    if not marks[clip] then
        marks[clip] = -1
        for _, k in m.e:events(clip) do
            if k.name == "an" then marks[clip] = k.t end
        end
    end
    local left = (marks[clip] - m.e.clip_time) / math.max(m.e.clip_speed, 0.1)
    return if left > 0 then left else nil
end
local pressed = false
local function tap(key, more)
    pressed = not pressed
    more[key] = pressed
    return more
end

return function()
    local hero = world:find("hero")
    local me = combat.of(hero)
    if not me then return {} end
    if me:dead() then fail(`the thief died in the phase {phase}: {harm()}, at most {store.most or 0} at once`) end
    if phase == "sneak" then
        if store.seen then
            local by = world:find(store.by)
            fail(`{store.by} at {by.pos} looking {by.yaw} saw the thief on the way in, at {hero.pos}, lit {hero.lit}`)
        end
        if store.taken then
            phase, since = "leave", time.now
            return {}
        end
        if dist(flat(hero.pos), flat(world:find("siegel").pos)) < 2.1 then
            return { use = math.floor(time.now * 4) % 2 == 0 }
        end
        if dist(hero.pos, HIN[k]) < 0.8 then
            k, way = math.min(k + 1, #HIN), nil
        end
        waiting = k == BRESCHE and (waiting or dist(hero.pos, HIN[k - 1]) < 0.9) and not clear(hero)
        return if waiting then {} else steer(hero, HIN[k])
    end
    if phase == "leave" then
        if not store.unseen then fail("the seal was not taken unseen") end
        if time.now - since < 2 then return {} end
        phase, since, way = "fight", time.now, nil
    end
    -- Mitten in den Hof und warten, bis sie kommen
    local down, close, near, soon = 0, nil, 99, 99
    for _, m in ai.list do
        if m.gone then
            down += 1
        elseif m.f and m.kind ~= "civilian" then
            local d = dist(m.e.pos, hero.pos)
            if d < near and math.abs(m.e.pos.y - hero.pos.y) < 1 then
                close, near = m, d
            end
            if d < 3.4 then soon = math.min(soon, lands(m) or 99) end
        end
    end
    if (store.most or 0) > 2 then fail(store.most .. " guards struck at once, only two may") end
    if down >= 2 then
        local secs = math.floor(time.now - since)
        pass(`seal taken unseen, then {down} guards beaten in {secs} s, at most {store.most or 0} at once`)
    end
    if time.now - since > 40 and not store.seen then fail("nobody noticed a thief who runs through the yard") end
    if not close or near > 2.6 then
        local r = steer(hero, if close and near < 9 then close.e.pos else v3(1, 0, 3))
        r.sprint = near > 9
        return r
    end
    way = nil
    -- Kurz bevor es wehtut ausweichen. Holt einer aus, keinen eigenen Hieb mehr beginnen: Aus dem käme er nicht heraus
    if soon < 0.22 then return tap("dodge", { x = 1, y = -0.3 }) end
    if soon < 0.55 then return {} end
    return tap("attack", steer(hero, close.e.pos))
end
