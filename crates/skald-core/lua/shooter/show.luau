-- Wie ein Schütze von außen aussieht: Waffe in der Hand, Haltungen des Oberkörpers, Mündung, Einschläge, Fallen.
-- Ohne Bild (`shooter.quiet`) entfällt alles davon, das Spiel ist dasselbe.
local arms = require("skald/arms")
local carry = require("skald/shooter/carry")
local impact = require("skald/shooter/impact")
local noise = require("skald/shooter/noise")
local past = require("skald/shooter/past")
local V = { impact = impact, seen = {} }
local shooter

function V.setup(m) shooter = m end

-- Hat die Figur diese Animation? Gemerkt je Modell
local known = {}
local function has(e, clip)
    local k = known[e.model]
    if not k then
        k = {}
        known[e.model] = k
    end
    if k[clip] == nil then k[clip] = (pcall(function() return e:events(clip) end)) end
    return k[clip]
end
local sound = noise.play

function V.new(s)
    s.look = { up = 0, back = 0, lay = {} }
    carry.take(s)
end
function V.remove(s)
    if s.look then impact.smoke(s.look, 0) end
    if s.look and s.look.gun then s.look.gun:remove() end
    s.look = nil
end
function V.changed(s)
    if s.look then carry.take(s) end
end
-- Mündung in der Welt. In der Ich-Ansicht dort, wo man sie sieht
function V.muzzle(s)
    if s.hands and s.hands.gun then return s.hands:muzzle() end
    local l = s.look
    if l and l.gun then return l.gun:spot(v3(table.unpack(l.w.hold.muzzle))) end
    return s:eye() + s:aim() * 0.5
end

-- Eine Hülse verlässt die Waffe: gleich beim Schuss, oder wenn die Hand den Verschluss öffnet
local function case(s, w)
    local h = w.hold.eject
    if not h or w.flash.shells <= 0 then return end
    local at
    if s.first then
        if not s.hands or not s.hands.gun then return end
        at = s.hands:port()
    elseif s.look and s.look.gun then
        at = s.look.gun:spot(v3(table.unpack(h)))
    else
        return
    end
    impact.shell(at, vector.normalize(vector.cross(s:aim(), UP)), w.flash, s.e.vel)
    noise.case(w, at)
end

-- Oberkörper: halten, zielen, neigen --------------------------------------
local function lay(s, slot, clip, weight, o)
    local l = s.look.lay
    local had = l[slot]
    if not clip or not has(s.e, clip) then
        if had then s.e:overlay(slot, nil, { fade = 0.12 }) end
        l[slot] = nil
        return
    end
    -- Nur neu anlegen, wenn sich etwas geändert hat
    if had and had.clip == clip and math.abs(had.weight - weight) < 0.02 then return end
    s.e:overlay(slot, clip, { fade = if had and had.clip == clip then 0.03 else (o or 0.14), weight = weight })
    l[slot] = { clip = clip, weight = weight }
end
local function pose(s, dt)
    local a, w, l = s.arms, s.look.w, s.look
    -- Geduckt: `low` in den Bewegungen der Figur, falls es dort steht
    local low = if s.s.duck > 0.4 then 1 else 0
    if l.low ~= low and not l.stiff then
        l.low = low
        l.stiff = not pcall(function() s.e:param("low", low) end)
    end
    if not w then return end
    local p = w.hold.pose
    local up = a.aim > 0.05 or a.since < 1.1 or (s.command and s.alert)
    if s.s.runs then up = a.since < 0.35 end
    l.up = clamp(l.up + (if up then dt / 0.16 else -dt / 0.3), 0, 1)
    if a.reload > 0 and has(s.e, `{p}_reload`) then
        if not l.loads then
            l.loads = true
            s.e:grip(nil)
            s.e:overlay("act", `{p}_reload`, { fade = 0.15 })
        end
    elseif l.loads then
        l.loads = false
        s.e:overlay("act", nil, { fade = 0.15 })
    end
    if not l.loads then carry.hold(s, w, l.up) end
    lay(s, "gun", if l.up > 0.5 then `{p}_aim` else `{p}_hold`, 1)
    local tilt = s.s.pitch / 60
    local k = clamp(math.abs(tilt), 0, 1) * l.up
    lay(s, "tilt", if k < 0.03 then nil elseif tilt > 0 then `{p}_up` else `{p}_down`, k, 0.05)
end

function V.tick(s, dt)
    local l = s.look
    if not l then return end
    local w = arms.now(s.arms)
    if (w and w.name) ~= l.name then
        carry.take(s)
        l.case = nil
    end
    if s:dead() then
        l.case = nil
        if l.curl then impact.smoke(l, 0) end
        return
    end
    pose(s, dt)
    if l.curl then impact.curl(l, dt, V.muzzle(s), s:aim()) end
    if l.w then noise.cues(s, l.w, l) end
    if l.case then
        l.case -= dt
        if l.case <= 0 then
            l.case = nil
            if l.w then case(s, l.w) end
        end
    end
    carry.kick(s, dt)
end

-- Ereignisse --------------------------------------------------------------
local shots = 0
local function tracers(s, w, ev, at)
    shots += 1
    if w.flash.tracer <= 0 or shots % w.flash.tracer ~= 0 then return end
    for i, dir in ev.dirs do
        local hits = ev.hits[i]
        local last = hits and hits[#hits]
        local to = if last then last.pos else ev.from + dir * math.min(w.range, 120)
        if dist(at, to) > 3 then
            local thin = #ev.dirs > 1
            fx:tracer({ from = at, to = to, width = if thin then 0.006 else 0.011, len = if thin then 1.5 else 3 })
        end
    end
end
function V.fire(s, ev)
    if shooter.quiet then return end
    local w = ev.weapon
    local mine = s.first
    if s.look then s.look.back = 0.035 * clamp(w.damage * w.pellets / 25, 0.6, 2.4) end
    if s.hands then s.hands:kick(w, ev) end
    if s.seat and w.recoil.shake > 0 then
        cam:view(s.seat.pane):shake(w.recoil.shake * lerp(1, 0.5, s.arms.aim))
    end
    if w.kind == "blade" then
        local clips = w.blade.clips
        if #clips > 0 and s.look then
            s.look.cut = (s.look.cut or 0) % #clips + 1
            s.e:overlay("act", clips[s.look.cut], { fade = 0.05 })
        end
        sound(s, w.sound.fire, { pitch = rand(0.95, 1.05) })
        return
    end
    local at = V.muzzle(s)
    local dir = ev.dirs[1]
    impact.flash(at, dir, w.flash, mine)
    if s.look then impact.smoke(s.look, w.flash.smoke * (if mine then 0.5 else 1)) end
    if w.flash.shell_at > 0 and s.look then s.look.case = w.flash.shell_at else case(s, w) end
    tracers(s, w, ev, at)
    noise.shot(s, w, ev.from, at)
    noise.pass(s, w, ev)
    -- Bei Schrot reicht es, wenn man ein paar davon hört
    for i, hits in ev.hits do
        for _, x in hits do
            impact.hit(x, ev.dirs[i], clamp(w.damage / 30, 0.4, 2))
            if i <= 3 then
                impact.sound(x, w)
                noise.glance(x, ev.dirs[i], w)
            end
        end
    end
    past.shot(ev, at, s.e)
end
function V.event(s, ev)
    if shooter.quiet then return end
    local w = ev.weapon
    if ev.kind == "reload" then
        sound(s, w.sound.reload)
        if s.hands then s.hands:reload(ev.secs) end
    elseif ev.kind == "equip" then
        sound(s, w.sound.equip)
        if s.hands then s.hands:draw() end
        if s.look then carry.take(s) end
    elseif ev.kind == "empty" then
        sound(s, w.sound.empty)
    end
end
function V.land(s, w, dir, h)
    if not shooter.quiet then impact.hit(h, dir, 1) end
end
function V.bounce(x, h, speed)
    if shooter.quiet then return end
    audio:hit("grenade", h.surface, clamp(speed / 8, 0.1, 1), { pos = x.pos })
end
function V.blast(pos, b)
    if shooter.quiet then return end
    impact.blast(pos, b)
    past.blast(pos, b)
end
function V.slash(s, w, hit, wall)
    if shooter.quiet then return end
    if hit then
        sound(s, w.sound.hit, { pitch = rand(0.94, 1.06) })
    elseif wall then
        impact.hit(wall, wall.dir, 0.6)
        audio:hit("blade", wall.surface, 0.5, { pos = wall.pos })
    end
    if s.hands then s.hands:struck(hit or wall ~= nil) end
end

-- Fallen und wiederkommen --------------------------------------------------
V.falls = { "die", "death", "sterben" }
function V.fallen(s, dir, o)
    local e, l = s.e, s.look
    if shooter.decides then e.solid, e.hurtable = false, false end
    if not l then return end
    for _, slot in { "gun", "tilt", "act" } do
        e:overlay(slot, nil, { fade = 0.1 })
        l.lay[slot] = nil
    end
    l.loads = false
    e:grip(nil)
    for _, c in V.falls do
        if has(e, c) then
            -- Beim Mitspieler kommt diese Bewegung vom Server
            if shooter.decides then e:play(c, { fade = 0.08, hold = true }) end
            break
        end
    end
    -- Die Waffe fällt aus der Hand
    if l.gun then
        l.gun:detach()
        l.gun:remove()
        l.gun = nil
        l.name = nil
    end
end
function V.risen(s)
    if not s.look then return end
    fx:clear_decals(0, s.e)
    s.look.up, s.look.back = 0, 0
    carry.take(s)
    if s.hands then s.hands:draw() end
end

return V
