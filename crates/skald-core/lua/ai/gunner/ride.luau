-- Testspieler und Fahrzeuge: einsteigen, wenn der Weg weit ist, mit `car:course` fahren, mitfahren und dabei schießen.
-- Wo ein Auto durchpasst, sagt das Netz einer [[nav.agent]], die mindestens so breit ist. Ohne eine gehen alle zu Fuß.
local shooter = require("skald/shooter")
local ride = require("skald/shooter/ride")
local legs = require("skald/ai/gunner/legs")
local R = {}

local FAR = 45 -- Meter bis zum Ziel, ab denen sich ein Auto lohnt
local NEAR = 25 -- so weit geht er dafür
local TOP = 17 -- m/s. Schneller hat neben ihm keiner mehr etwas zu treffen

local function net(r)
    if r.net == nil then
        r.net = false
        for _, a in nav.agents do
            if a.radius >= r.car.size.x * 0.5 and (not r.net or a.radius < r.net.radius) then r.net = a end
        end
    end
    return r.net
end
-- Der Weg dieses Autos zu einem Ziel. nil: Es gibt keinen, oder er ist zu kurz. Steht es verkehrt herum, wendet es
local function plan(r, to)
    local p = r.plan
    if p and time.now - p.t < 3 and dist(p.to, to) < 5 and dist(p.from, r.e.pos) < 2 then return p.way end
    p = { t = time.now, to = to, from = r.e.pos }
    r.plan = p
    local a = net(r)
    local way = a and nav:path(r.e.pos, to, { agent = a.name })
    if not way or way.length < FAR * 0.7 then return nil end
    if dist(way.points[#way.points], to) > 16 then return nil end
    p.way = way.points
    return p.way
end

-- Plätze, zu denen schon jemand unterwegs ist
local function claimed(r, i, b)
    local c = r.claims and r.claims[i]
    return c ~= nil and c.b ~= b and c.till > time.now and not c.b.s:dead() and c.b.lift ~= nil
end
local function expected(r, b)
    for i in r.d.seat do
        if not r.seats[i] and claimed(r, i, b) then return true end
    end
    return false
end
local function at_wheel(r)
    for i, q in r.d.seat do
        if q.drives and r.seats[i] then return r.seats[i] end
    end
    return nil
end
local function sound(r)
    return r.e.alive and r.wreck <= 0 and r.hp > r.d.hp * 0.4 and r.car.up.y > 0.7 and math.abs(r.car.speed) < 2
end
-- Ein Mensch der eigenen Mannschaft geht gerade darauf zu: Der darf ans Steuer
local function wanted(b, r)
    for _, s in shooter.list do
        if s == b.s or not s.p or s.p.bot or s.ride or s:dead() or s.team ~= b.s.team or s.team == "" then continue end
        if dist(s.e.pos, r.e.pos) > 16 or vector.magnitude(flat(s.e.vel)) < 0.8 then continue end
        if math.abs(wrap(yaw_to(s.e.pos, r.e.pos) - s.s.yaw)) < 30 then return true end
    end
    return false
end
-- Welcher Platz in diesem Auto für ihn taugt
local function seat(b, r)
    local s = b.s
    local own = ride.crew(r)
    if own and (s.team == "" or own.team ~= s.team) then return nil end
    local driver, wheel = at_wheel(r), nil
    for i, q in r.d.seat do
        if q.drives and not r.seats[i] then
            wheel = i
            if claimed(r, i, b) then driver = r.claims[i].b.s end
        end
    end
    if not driver then return if wheel and not wanted(b, r) and plan(r, b.goal.pos) then wheel else nil end
    if s.team == "" or driver.team ~= s.team then return nil end
    -- Bei einem Menschen steigt er gern ein, bei einem Testspieler nur, wenn beide dasselbe vorhaben
    local other = driver.bot
    if other and (driver.course or not other.goal or dist(other.goal.pos, b.goal.pos) > 25) then return nil end
    for i, q in r.d.seat do
        if not q.drives and not r.seats[i] and not claimed(r, i, b) then return i end
    end
    return nil
end
local function look_around(b)
    if (b.no_lift or 0) > time.now or dist(b.goal.pos, b.e.pos) < FAR then return end
    b.no_lift = time.now + 1
    local pick, near
    for _, r in ride.list do
        if not r.e.alive then continue end
        local d = dist(r.e.pos, b.e.pos)
        if d > NEAR or near and d > near or not sound(r) then continue end
        local i = seat(b, r)
        if i then pick, near = { r = r, i = i, till = time.now + 5 + d / 4 }, d end
    end
    b.lift = pick
    if pick then
        pick.r.claims = pick.r.claims or {}
        pick.r.claims[pick.i] = { b = b, till = pick.till }
    end
end

-- Zu Fuß: Lohnt sich ein Auto? Wahr, solange er auf dem Weg zu einem ist
function R.board(b)
    local s = b.s
    if #ride.list == 0 or not nav.ready or not b.goal or s.carries then
        b.lift = nil
        return false
    end
    if not b.lift then look_around(b) end
    local l = b.lift
    if not l then return false end
    if l.till < time.now or l.r.seats[l.i] or not sound(l.r) then
        b.lift, b.no_lift = nil, time.now + 8
        return false
    end
    if l.r.d.seat[l.i].drives and wanted(b, l.r) then
        -- Gleich noch einmal nachsehen, dann vielleicht als Beifahrer
        b.lift, b.no_lift = nil, time.now + 1.5
        return false
    end
    if dist(ride.door(l.r, l.i), b.e.pos) < 2.2 or ride.near(s) == l.r then
        b.lift = nil
        legs.halt(b)
        ride.enter(s, l.r, l.i)
        b.mode, b.why = "ride", `gets into {l.r.d.title}`
        return true
    end
    b.mode, b.why = "goal", `walks to {l.r.d.title}`
    legs.go(b, ride.door(l.r, l.i), { near = 0.8 })
    return true
end

local function out(b, why, wait)
    b.s.course, b.no_lift = nil, time.now + (wait or 6)
    b.why = why
    ride.leave(b.s)
end
-- Um die eigenen Leute fährt er herum, oder er wartet. Gegner müssen selbst sehen, wo sie bleiben
local function friends(b, r)
    local out = {}
    for _, s in shooter.list do
        if s.ride or s:dead() or s.team ~= b.s.team or s.team == "" then continue end
        if dist(s.e.pos, r.e.pos) < 60 then table.insert(out, s.e) end
    end
    return out
end
-- Losfahren. Falsch, wenn es dorthin keinen Weg gibt
local function set_out(b, r)
    local way = b.goal and plan(r, b.goal.pos)
    if not way then return false end
    b.s.course = r.car:course(way, { level = 0.3 + b.l.recoil * 0.4, pace = TOP, agent = net(r).name })
    b.heads = b.goal.pos
    return true
end
local function drive(b, r)
    b.mode, b.sees, b.watch = "ride", false, nil
    local c = b.s.course
    if r.hp < r.d.hp * 0.2 and math.abs(r.car.speed) < 7 then return out(b, "the car is about to blow up") end
    if not c then
        b.why = "waits for the others"
        if b.s.e.seated < 1 or expected(r, b) then return end
        if not set_out(b, r) then return out(b, "there is no way for the car") end
        c, b.again = b.s.course, false
    end
    b.why = if c.turning then "turns the car" elseif b.goal then `drives: {b.goal.why or "objective"}` else "drives"
    c:mind(friends(b, r))
    -- Einmal sucht er von hier aus einen anderen Weg, beim zweiten Mal geht er zu Fuß weiter
    if c.lost > 3 then
        r.plan = nil
        if b.again or not set_out(b, r) then return out(b, "the car is stuck", 20) end
        b.again = true
        return
    end
    if c.left < 4 and math.abs(r.car.speed) < 1.5 then return out(b, "arrived") end
    -- Unterwegs hat sich das Ziel geändert
    if b.goal and dist(b.goal.pos, b.heads) > 15 and c.left > 20 and not c.turning then set_out(b, r) end
end
-- Im Auto, statt zu Fuß zu denken. Wen er sieht, steht schon fest
function R.think(b)
    local s = b.s
    local r = s.ride
    b.way = r.e.yaw
    if s.leaving then return end
    if ride.drives(s) then return drive(b, r) end
    b.mode, b.why = if b.sees then "fight" else "ride", if b.sees then `sees {b.foe.name}` else "rides along"
    b.watch = nil
    -- Aussteigen, wenn keiner mehr fährt oder das eigene Ziel da ist
    local slow, driver = math.abs(r.car.speed) < 2.5, at_wheel(r)
    local alone = not driver or driver.leaving
    b.alone = if alone and slow then (b.alone or 0) + 1 else 0
    local here = slow and s.e.seated >= 1 and b.goal and dist(b.goal.pos, b.e.pos) < 14
    if b.alone > 4 or here and (alone or not driver.bot) then out(b, "gets out") end
end
-- Hände und Füße im Auto: Ohne Weg steht es auf der Handbremse
function R.step(b, c) c.x, c.y, c.jump = 0, 0, b.s.course == nil end
function R.forget(b) b.lift, b.alone, b.s.course = nil, 0, nil end

return R
