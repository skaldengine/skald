-- scene: kampf
-- time: 240
-- Bot for `skald test`: takes the sword without losing a potion, parries, dodges, strikes and wins the duel.
-- Fails when one of the events of skald/combat stays away, when the second blade does not arrive in the left hand,
-- or when the game is saved in the middle of the fight.
local combat = require("skald/combat")
local S, H = require("kampf/stand"), require("kampf/held")
local held, guard = S.held, S.waechter
local t, worst, slow = 0, 0, false

local function toward(p, more)
    local i, d = more or {}, flat(p - held.pos)
    if vector.magnitude(d) < 0.05 then return i end
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    d = vector.normalize(d)
    i.x, i.y = vector.dot(d, vector.cross(ahead, UP)), vector.dot(d, ahead)
    return i
end
local function expect(ok, text)
    if not ok then fail(text) end
end
-- When a blow of the guard lands: seconds of its clip, counted from the start
local LANDS = { hieb1 = 0.24, hieb2 = 0.17, schwer = 0.62, kreuz = 0.48 }
local pressed = false
local function tap(key)
    pressed = not pressed
    return { [key] = pressed }
end

local function won()
    local n = S.n
    expect(S.phase == 2 and n.phase == 1, "the second phase never began")
    expect(S.zweihaendig, "the second blade never came")
    expect(dist(S.zweites.pos, guard:bone("hand_l")) < 0.4, "the second blade is not in the left hand")
    for _, what in { "hit", "treffer", "parade", "ausgewichen", "taumeln", "blitz", "spur" } do
        expect((n[what] or 0) > 0, `the event "{what}" never came`)
    end
    expect(worst > 2, `the camera never tipped, most was {worst} degrees`)
    expect(math.abs(cam.roll) < 1, `the camera stays tipped by {cam.roll} degrees`)
    expect(slow, "no hit stop was felt")
    expect(n.gespeichert == 1, `saved {n.gespeichert or 0} times after the fight, expected 1`)
    pass(`won in {math.floor(t)} s: {n.treffer} hits, {n.parade} parries, {n.ausgewichen} dodges, {n.blitz} bolts`)
end

local since = 0
return function(dt)
    t += dt
    worst = math.max(worst, math.abs(cam.roll))
    slow = slow or time.scale == 1 and time.dt < time.real_dt * 0.3
    if store.duel == "won" then
        since += dt
        return if since > 3 then won() else {}
    end
    if store.duel == "lost" then fail(`the hero lost after {math.floor(t)} s, the guard had {combat.of(guard).hp}`) end
    if S.ort == "stille" then
        if not H.bewaffnet and dist(held.pos, S.stein.pos) > 1.2 then return toward(S.stein.pos) end
        return if H.f.state == "frei" then tap("use") else {}
    end
    if S.ort == "ende" then return {} end
    if t < 12 then expect(H.traenke == 3, "taking the sword also drank a potion") end
    expect(not S.n.gespeichert, "the game was saved in the middle of the fight")
    local f, g = combat.of(held), combat.of(guard)
    local lands, at, d = LANDS[guard.clip], guard.clip_time, dist(held.pos, guard.pos)
    if lands and g.state == "angriff" and d < 3.6 and at < lands + 0.2 then
        -- The heavy blow is dodged, the others are parried
        if at > lands - 0.06 and f:ready() then return tap(if guard.clip == "schwer" then "dodge" else "block") end
        return {}
    end
    -- Out of the circle that warns
    if guard.clip == "ruf" then return toward(v3(held.pos.z, 0, -held.pos.x)) end
    if f.hp < 60 and H.traenke > 0 and f:ready() then return tap("use") end
    if d > 1.9 then return toward(guard.pos) end
    return if g.state == "taumeln" then tap("heavy") else tap("attack")
end
