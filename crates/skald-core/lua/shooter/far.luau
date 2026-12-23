-- Schützen, die jemand anders rechnet: Stellung und Bewegung kommen von der Engine, hier folgt der Rest, nämlich
-- Blick, Waffe, Nachladen, Leben. Der Zustand der Waffe wird nur so weit geführt, wie man ihn sieht.
local arms = require("skald/arms")
local ability = require("skald/ability")
local ride = require("skald/shooter/ride")
local F = {}
local shooter, show, fire

function F.setup(m)
    shooter = m
    show, fire = require("skald/shooter/show"), require("skald/shooter/fire")
end

-- Leben nach dem Wort des Servers. Nachricht und Feld kommen nicht im selben Bild an: `sure` überbrückt das
function F.vitals(s, dt)
    local f = s.e.net
    s.sure = math.max(0, (s.sure or 0) - dt)
    s.held = f.held
    s.s.armour = f.armour
    if s.sure > 0 then return end
    if f.down then
        if not s:dead() then F.fall(s, UP, {}) end
    elseif s:dead() then
        F.rise(s)
    else
        s.f.hp = math.max(f.health, 1)
    end
end
function F.fall(s, dir, o)
    s.sure = 0.6
    s.f.hp = 0
    s.u:reset()
    ride.leave(s, 0)
    show.fallen(s, dir, o)
end
function F.rise(s, yaw)
    s.sure = 0.6
    s:respawn(nil, yaw or s.e.yaw)
end

function F.step(s, dt)
    if dt <= 0 then return end
    local f, a, st = s.e.net, s.arms, s.s
    F.vitals(s, dt)
    ride.follow(s)
    s.f:update(dt)
    if s:dead() then
        st.dead += dt
        show.tick(s, dt)
        return
    end
    st.yaw = (st.yaw + wrap(f.yaw - st.yaw) * (1 - math.exp(-28 * dt))) % 360
    st.pitch = damp(st.pitch, f.pitch, 28, dt)
    st.duck, st.runs = f.duck, f.runs
    if f.slot > 0 and f.slot ~= a.at and a.list[f.slot] then
        a.at, a.reload, a.aim = f.slot, 0, 0
        show.event(s, { kind = "equip", s = s, weapon = arms.now(a) })
    end
    local w = arms.now(a)
    if w then
        a.mags[a.at], a.stock[a.at] = f.mag, f.stock
        if f.loads and a.reload <= 0 and not s.loads then
            a.whole = if f.mag <= 0 and not w.reload.each then w.reload.empty else w.reload.secs
            a.reload = a.whole
            show.event(s, { kind = "reload", s = s, weapon = w, secs = a.whole })
        end
        s.loads = f.loads
        a.reload = if f.loads then math.max(0.01, a.reload - dt) else 0
        a.aim = clamp(a.aim + (if f.aims then dt else -dt) / math.max(w.aim.secs, 0.01), 0, 1)
        a.since += dt
    end
    ability.step(s.u, dt)
    fire.step(s, dt)
    show.tick(s, dt)
end
-- Ein Schuss, den der Server gemeldet hat: dieselben Kugeln wie dort, aus Nummer und Achse
function F.shot(s, slot, n, dir, spread)
    local a = s.arms
    if s:dead() or not a.list[slot] then return end
    a.at, a.shots, a.since = slot, n, 0
    local w = arms.now(a)
    fire.shot(s, {
        kind = "fire", s = s, weapon = w, n = n, spread = spread, ahead = dir,
        dirs = arms.rays(a, w, yaw_to(v3(), dir), math.deg(math.asin(clamp(dir.y, -1, 1))), spread),
    })
end

return F
