-- Fahrzeuge im Gefecht: einsteigen, fahren, vom Beifahrersitz schießen. Was ein Fahrzeug aushält, steht in
-- `rides/<name>.toml`, was ihm geschieht, in `skald/shooter/ride/harm`. Beschreibung in docs/en/weapons.md#vehicles
-- Ein Schütze trägt `ride`, sein Fahrzeug, und `place`, die Nummer des Platzes.
local desc = require("skald/shooter/ride/desc")
local R = { list = {}, load = desc.load, check = desc.check }
local by_id = {}
local shooter

function R.setup(m)
    shooter = m
    require("skald/shooter/ride/harm")(R, m)
end
function R.of(e) return e and by_id[e.id] end

-- Aus einem Auto der Szene ein Fahrzeug für Schützen machen. `what`: Name einer Datei in rides/ oder eine Tabelle
function R.new(e, what)
    if not e or not e.car then error("ride.new needs an entity with car = \"…\" in the scene", 0) end
    local d = if type(what) == "table"
        then desc.make("ride", what, function(t) error(t, 0) end)
        else desc.load(what)
    local r = {
        e = e, car = e.car, d = d, hp = d.hp, seats = {}, home = { pos = e.pos, yaw = e.yaw }, wreck = 0, idle = 0,
        tipped = 0, steer = 0, at = 0, fx = {}, ran = setmetatable({}, { __mode = "k" }), told = {},
        -- Steht es in net.toml, erfahren alle, wie es ihm geht
        shared = (pcall(function() return e.net.hp end)),
    }
    -- Am Steuer sitzt, wer einsteigt, und nicht das Modell eines Fahrers
    r.car.held, r.car.manned = true, false
    by_id[e.id] = r
    table.insert(R.list, r)
    return r
end
function R.remove(r)
    for _, s in table.clone(r.seats) do
        R.leave(s, 0)
    end
    for _, id in r.fx do
        fx:stop(id)
    end
    by_id[r.e.id] = nil
    local i = table.find(R.list, r)
    if i then table.remove(R.list, i) end
end

-- Vor allen Schützen: Fahrzeuge vergessen, die es nicht mehr gibt
function R.clean()
    for i = #R.list, 1, -1 do
        if not R.list[i].e.alive then R.remove(R.list[i]) end
    end
end

local function vec(t) return v3(t[1], t[2], t[3]) end
-- Eine Stelle neben dem Fahrzeug, in seinen Achsen, aber auf der Höhe seines Bodens
local function beside(r, x, z) return r.e.pos + flat(r.e.right) * x - flat(r.e.forward) * z end

-- Wo man für diesen Platz einsteigt
function R.door(r, i) return beside(r, r.d.seat[i].out[1], r.d.seat[i].out[3]) end

-- Sitze ---------------------------------------------------------------------
function R.seat(s) return s.ride and s.ride.d.seat[s.place] end
function R.drives(s)
    local q = R.seat(s)
    return q ~= nil and q.drives
end
-- Kann er gerade schießen? Wer fährt oder noch einsteigt, hat keine Hand frei
function R.armed(s)
    local q = R.seat(s)
    return not q or q.shoots and not q.drives and not s.leaving and s.e.seated >= 1
end
-- Was seine Schüsse nicht aufhält
function R.skip(s) return s.ride and { s.ride.e } or nil end
-- Augen: am Sitz, beim Ein- und Aussteigen auf dem Weg dorthin
function R.eye(s)
    local q = R.seat(s)
    local inside = s.ride.e:spot(vec(q.at) + vec(q.eye))
    local k = smooth(clamp(s.e.seated, 0, 1))
    return if k >= 1 then inside else s.stood + (inside - s.stood) * k
end

local function free(r, s)
    local best, near
    for i, q in r.d.seat do
        if r.seats[i] then continue end
        if q.drives then return i end
        local d = dist(beside(r, q.out[1], q.out[3]), s.e.pos)
        if not near or d < near then
            best, near = i, d
        end
    end
    return best
end
-- In welches Fahrzeug er von hier aus einsteigen könnte, und auf welchen Platz
function R.near(s)
    if #R.list == 0 or s.ride or s.busy or s:dead() then return nil end
    for _, r in R.list do
        if r.wreck > 0 or not r.e.alive or math.abs(r.car.speed) > 3 then continue end
        local d, half = s.e.pos - r.e.pos, r.car.size * 0.5
        if math.abs(d.y) > 2.5 or math.abs(vector.dot(d, r.e.right)) > half.x + r.d.reach then continue end
        if math.abs(vector.dot(d, r.e.forward)) > half.z + r.d.reach * 0.5 then continue end
        -- Zu Gegnern steigt niemand ein
        local own = R.crew(r)
        if own and (s.team == "" or own.team ~= s.team) then continue end
        local i = free(r, s)
        if i then return r, i end
    end
    return nil
end

local function vacate(s)
    local r = s.ride
    if not r then return end
    if r.seats[s.place] == s then r.seats[s.place] = nil end
    s.ride, s.place, s.leaving, s.course = nil, nil, nil, nil
    if s.look and s.look.gun and s.look.gun.alive then s.look.gun.visible = true end
    if s.hop then s.s.push = flat(s.hop) * 0.5 end
    s.hop = nil
end
function R.enter(s, r, i, secs)
    local q = r.d.seat[i]
    if not q then error(`ride: {r.d.name} has no seat {i}`, 0) end
    local stood = if s.ride then s.stood else s:eye()
    vacate(s)
    s.e:sit(r.e, {
        at = vec(q.at), yaw = q.yaw, legs = { q.legs[1], q.legs[2] }, out = vec(q.out), seconds = secs or 0.8,
    })
    s.ride, s.place, s.leaving, s.stood, s.hop = r, i, false, stood, nil
    r.seats[i] = s
    if q.drives then
        r.last, r.steer = s, 0
        if shooter.decides then r.car.held = false end
    end
    emit("ride", { s = s, ride = r, seat = i, on = true })
end
-- Auf welcher Seite Platz ist, erst die eigene
local function way(r, q)
    local x, z = q.out[1], q.out[3]
    local from = r.e.pos + UP * 0.9
    for _, a in { x, -x } do
        local to = beside(r, a, z)
        local d = to - from + UP * 0.9
        if not world:ray(from, d, vector.magnitude(d) + 0.3, r.e) then return if a < 0 then "left" else "right", to end
    end
    return if x < 0 then "left" else "right", beside(r, x, z)
end
function R.leave(s, secs)
    local r, q = s.ride, R.seat(s)
    if not r or s.leaving and secs ~= 0 then return end
    -- Das Fahrzeug ist fort: Es bleibt nur, aufzustehen
    if not r.e.alive then
        if s.e.alive then s.e:dismount(0) end
        emit("ride", { s = s, ride = r, seat = s.place, on = false })
        return vacate(s)
    end
    local side, to = way(r, q)
    s.stood, s.hop, s.leaving = to + UP * s.eye_height, r.car.vel, true
    if s.e.alive then s.e:dismount(secs or 0.7, side) end
    if q.drives and shooter.decides then
        local car = r.car
        car.throttle, car.brake, car.steer, car.handbrake, car.held = 0, 0, 0, 0, true
    end
    emit("ride", { s = s, ride = r, seat = s.place, on = false })
    if secs == 0 then vacate(s) end
end
local function toggle(s)
    if s.ride then
        R.leave(s)
        return
    end
    local r, i = R.near(s)
    if r then R.enter(s, r, i) end
end
-- Die Taste zählt, wenn sie heruntergeht
function R.ask(s, c)
    local press = c.use and not s.pressed
    s.pressed = c.use or false
    -- Testspieler brauchen die Taste nur für Ladungen
    if not press or #R.list == 0 or not shooter.decides or s.p and s.p.bot then return end
    if shooter.later then table.insert(shooter.later, function() toggle(s) end) else toggle(s) end
end
-- Mitspieler: Der Server sagt, wer wo sitzt
function R.follow(s)
    local f = s.e.net
    local r, i = R.of(f.ride), f.seat
    if r and not s:dead() then
        -- Wer dort noch sitzt, steigt gerade aus: Das kann ein paar Pakete später ankommen
        local other = r.seats[i]
        if other and other ~= s and not other.leaving then return end
        if s.ride ~= r or s.place ~= i or s.leaving then R.enter(s, r, i) end
    elseif s.ride and not s.leaving then
        R.leave(s, if s:dead() then 0 else nil)
    end
end

-- Schritte -------------------------------------------------------------------
-- Tasten sind ganz oder gar nicht: Die Lenkung wandert, je schneller er fährt, desto ruhiger
local function pedals(r, c, dt)
    local car = r.car
    local calm = 1 / (1 + math.max(car.speed, 0) / 38)
    local more = math.abs(c.x) > math.abs(r.steer) and c.x * r.steer >= 0
    local k = dt * (if more then 1.4 + 3.2 * calm else 3.2 + 3.5 * calm)
    r.steer += clamp(c.x - r.steer, -k, k)
    car.steer, car.throttle, car.brake = r.steer, clamp(c.y, 0, 1), clamp(-c.y, 0, 1)
    car.handbrake = if c.jump then 1 else 0
end
-- Statt zu gehen
function R.step(s, c, dt)
    local st = s.s
    s.e.vel = v3()
    st.push, st.duck, st.runs, st.leapt, st.air = v3(), 0, false, c.jump or false, 0
    if not shooter.decides or not R.drives(s) or s.leaving then return end
    -- Ein Testspieler hat einen Weg, den der Fahrer aus `car:course` fährt
    if s.course then s.course:drive(dt) else pedals(s.ride, c, dt) end
end
-- Nach allen Schützen
function R.update(dt)
    R.clean()
    for _, r in table.clone(R.list) do
        if not r.e.alive then continue end
        for _, s in table.clone(r.seats) do
            if s.leaving then
                if not s.e.mounted then vacate(s) end
                continue
            end
            local w = shooter.arms.now(s.arms)
            local up = w and w.kind ~= "blade" and w.kind ~= "none" and R.armed(s)
            s.e:sit_aim(if up then s:aim() else nil)
            local gun = s.look and s.look.gun
            if gun and gun.visible == R.drives(s) then gun.visible = not R.drives(s) end
        end
        R.fate(r, dt)
    end
end

return R
