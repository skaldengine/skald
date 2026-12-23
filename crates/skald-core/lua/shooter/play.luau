-- Der Spieler dieses Rechners: Tasten und Maus zu Befehlen, Kamera in Ich- und Verfolgeransicht, Rückstoß im Bild.
local arms = require("skald/arms")
local hands = require("skald/shooter/hands")
local P = {
    view = "first", yaw = 0, pitch = 0, fov = 64, held = false, side = 1,
    -- Verfolgeransicht: Abstand, seitlich, hoch. Und dasselbe beim Zielen
    far = { 2.7, 0.46, 0.16 }, near = { 1.35, 0.42, 0.06 },
    -- Aktionen der Tasten: die erste, die es im Spiel gibt, zählt
    keys = {
        fire = { "fire", "attack" }, aim = { "aim", "heavy" },
        reload = { "reload", "heal" }, jump = { "leap", "dodge" },
        crouch = { "crouch", "block" }, run = { "sprint" }, sneak = { "walk" }, use = { "use" }, view = { "view" },
        next = { "weapon_next" }, prev = { "weapon_prev" }, shoulder = { "shoulder" },
    },
}
local shooter, me
local found = {}
local moved, near_dist = 0, 2.7

-- Name der Aktion zu einem Wunsch, falsch wenn es keine gibt
local function action(k)
    if found[k] == nil then
        found[k] = false
        for _, n in P.keys[k] or { k } do
            if pcall(input.down, input, n) then
                found[k] = n
                break
            end
        end
    end
    return found[k]
end
local function down(k)
    local n = action(k)
    return n and input:down(n) or false
end
local function pressed(k)
    local n = action(k)
    return n and input:pressed(n) or false
end
P.down, P.pressed = down, pressed

function P.zoom(s)
    local w = arms.now(s.arms)
    return if w then lerp(1, w.aim.zoom, smooth(s.arms.aim)) else 1
end
local function lens(fov, zoom) return math.deg(2 * math.atan(math.tan(math.rad(fov / 2)) / zoom)) end

-- Zielhilfe für den Stick: über einem Gegner dreht er langsamer
local function drag(s)
    local k = if input.pad then settings:get("access.aim_assist") or 0 else 0
    if type(k) ~= "number" or k <= 0 then return 1 end
    for _, h in world:shoot({ from = s:eye(), dir = s:aim(), range = 60, by = s.e, width = 0.5 }) do
        local t = h.zone and shooter.of(h.entity)
        if t and not t:dead() and (t.team == "" or t.team ~= s.team) then return 1 - 0.55 * k / 100 end
    end
    return 1
end
-- Blick drehen. Was gegen den Rückstoß gezogen wird, nimmt ihm etwas ab statt den Blick zu senken
local function turn_view(s)
    local a, k = s.arms, drag(s) / P.zoom(s)
    local dx, dy = -input.look_x * k, -input.look_y * k
    local px, py = 0, 0
    if a.rx * dx < 0 then px = clamp(dx, -math.abs(a.rx), math.abs(a.rx)) end
    if dy < 0 then py = math.max(dy, -a.ry) end
    P.yaw, P.pitch = (P.yaw + dx - px) % 360, clamp(P.pitch + dy - py, -85, 85)
    P.turned = { dx, dy }
    return if px ~= 0 or py ~= 0 then { -px, -py } else nil
end
local function slot(s)
    local a = s.arms
    for i = 1, 9 do
        if pressed(`weapon_{i}`) then return i end
    end
    local step = (if pressed("next") then 1 else 0) - (if pressed("prev") then 1 else 0)
    if step == 0 or #a.list < 2 then return nil end
    return arms.load(a.list[(a.at - 1 + step) % #a.list + 1]).slot
end
local function spell(s)
    for i, n in s.kit.abilities or {} do
        if down(`ability_{i}`) then return n end
    end
    return nil
end
-- Wohin die Schulterkamera zielt, vom Auge aus gesehen
local function through(s)
    if P.view == "first" or not P.at then return P.yaw, P.pitch end
    local a = s.arms
    local dir = shooter.ahead(P.yaw + a.rx, P.pitch + a.ry)
    local from = P.at + dir * near_dist
    local h = world:shoot({ from = from, dir = dir, range = 150, by = s.e })[1]
    local to = if h then h.pos else from + dir * 150
    local d = to - s:eye()
    if vector.magnitude(d) < 1.2 then return P.yaw, P.pitch end
    d = vector.normalize(d)
    return yaw_to(v3(), d) - a.rx, math.deg(math.asin(clamp(d.y, -1, 1))) - a.ry
end
-- Was der Spieler will. Einmal je Bild fragen
function P.command()
    local s = me
    if P.held or input.pointer_x and P.mouse ~= true then
        return { x = 0, y = 0, yaw = P.yaw, pitch = P.pitch }
    end
    local pull = turn_view(s)
    local yaw, pitch = through(s)
    s.command_x = input.x
    return {
        x = input.x, y = input.y, yaw = yaw, pitch = pitch, pull = pull, fire = down("fire"), aim = down("aim"),
        reload = pressed("reload"), jump = down("jump"), crouch = down("crouch"), run = down("run"),
        sneak = down("sneak"), use = down("use"), slot = slot(s), ability = spell(s),
    }
end

-- Ansichten ----------------------------------------------------------------
function P.show(view)
    P.view = view
    local s = me
    s.first = view == "first" and not s:dead()
    s.e.unseen = s.first
    if s.look and s.look.gun then s.look.gun.unseen = s.first end
    if s.hands then
        s.hands:remove()
        s.hands = nil
    end
    if s.first and not shooter.quiet then s.hands = hands.new(s) end
    P.smooth = nil
    cam:cut()
end
function P.start(s, o)
    shooter = require("skald/shooter")
    me, P.me = s, s
    P.yaw, P.pitch, P.held, P.at = s.e.yaw, 0, false, nil
    P.fov = o.fov or P.fov
    s.command = P.command
    P.dip, P.dipping = 0, 0
    P.show(o.view or "first")
end
-- Der Spieler gibt die Figur ab, etwa an eine Aufzeichnung oder beim Zuschauen
function P.rest(on)
    P.held = on
    if on then
        me.first = false
        me.e.unseen = false
        if me.hands then
            me.hands:remove()
            me.hands = nil
        end
        if me.look and me.look.gun then me.look.gun.unseen = false end
    else
        P.show(P.view)
    end
end

local function first(s, dt)
    local a = s.arms
    local pos = s:eye()
    -- Schritte und Aufkommen heben und senken den Blick ein wenig
    local pace = if s.e.grounded then s:tempo() else 0
    moved += pace * dt
    local k = clamp(pace / 5, 0, 1) * lerp(1, 0.25, a.aim)
    P.dipping += (-P.dip * 190 - P.dipping * 19) * dt
    P.dip += P.dipping * dt
    local step = moved * math.pi / 0.85
    pos += UP * (math.sin(step * 2) * 0.012 * k + P.dip) + s.e.right * (math.sin(step) * 0.008 * k)
    local dir = shooter.ahead(P.yaw + a.rx, P.pitch + a.ry)
    cam.pos, cam.target = pos, pos + dir
    cam.fov = lens(P.fov * (if s.s.runs then 1.03 else 1), P.zoom(s))
    cam.roll = damp(cam.roll, -(s.command_x or 0) * 0.5 + math.sin(step) * 0.15 * k, 10, dt)
    cam.see_through, cam.aperture = 0, 0
    P.at = pos
end
local function third(s, dt)
    local a = s.arms
    local q = smooth(a.aim)
    local yaw, pitch = P.yaw + a.rx, P.pitch + a.ry
    local dir = shooter.ahead(yaw, pitch)
    local right = dir_of(yaw - 90)
    if pressed("shoulder") then P.side = -P.side end
    P.shift = damp(P.shift or P.side, P.side, 9, dt)
    local head = s:eye() + UP * lerp(P.far[3], P.near[3], q)
    P.smooth = if P.smooth and vector.magnitude(P.smooth - head) < 3 then damp(P.smooth, head, 26, dt) else head
    local want, off = lerp(P.far[1], P.near[1], q), lerp(P.far[2], P.near[2], q) * P.shift
    -- Erst zur Seite, dann zurück, jeweils bis zur nächsten Wand
    local wall = world:ray(P.smooth, right * (if off < 0 then -1 else 1), math.abs(off) + 0.2)
    if wall then off = (if off < 0 then -1 else 1) * math.max(0, wall.dist - 0.2) end
    local from = P.smooth + right * off
    local free = want
    for _, o in { v3(), right * 0.18, right * -0.18, UP * 0.15 } do
        local h = world:ray(from + o, -dir, want + 0.25)
        if h then free = math.min(free, math.max(h.dist - 0.25, 0.3)) end
    end
    P.dist = math.min(free, damp(P.dist or want, free, 5, dt))
    near_dist = P.dist + 0.2
    local pos = from - dir * P.dist
    cam.pos, cam.target, cam.roll = pos, pos + dir, damp(cam.roll, 0, 8, dt)
    cam.fov = lens(P.fov * 0.86, lerp(1, P.zoom(s), 0.6))
    cam.focus, cam.see_through = P.dist, 0
    P.at = pos
end
-- Wer gefallen ist, sieht seine Figur von außen
local function fallen(s, dt)
    if s.first then P.rest(true) end
    P.held = false
    P.yaw = (P.yaw - input.look_x) % 360
    local mid = s.e.pos + UP * 0.6
    local back = -shooter.ahead(P.yaw, -24)
    local h = world:ray(mid, back, 3.4)
    local d = if h then math.max(0.5, h.dist - 0.25) else 3.2
    P.dist = damp(P.dist or 0.6, d, 3, dt)
    cam.pos, cam.target = mid + back * P.dist, mid
    cam.fov, cam.roll, cam.see_through = P.fov * 0.86, damp(cam.roll, 0, 6, dt), 0
    P.at = nil
end
function P.update(dt)
    local s = me
    if not s or P.held or not s.e.alive then return end
    if s:dead() then
        fallen(s, dt)
        P.was = true
        return
    end
    if P.was then
        P.was, P.dist = false, nil
        P.yaw, P.pitch = s.s.yaw, 0
        P.show(P.view)
    end
    if pressed("view") then P.show(if P.view == "first" then "third" else "first") end
    if P.view == "first" then first(s, dt) else third(s, dt) end
    if s.hands then s.hands:update(dt, P.turned or { 0, 0 }) end
    P.turned = nil
end
on("land", function(n)
    if n.s == me then P.dipping -= clamp((n.secs or 0.3) * 2.2, 0.4, 1.8) end
end)
on("hurt", function(n)
    if n.s == me and n.amount > 0 then cam:shake(clamp(n.amount / 90, 0.08, 0.4)) end
end)

-- Bild durch ein Zielfernrohr
function P.draw()
    local s = me
    if not s or not s.first then return end
    local w = arms.now(s.arms)
    if not w or not w.aim.scope or s.arms.aim < 0.85 then return end
    local k = (s.arms.aim - 0.85) / 0.15
    local cx, r = ui.width / 2, 470
    local black = { 0.004, 0.004, 0.005, k }
    ui:rect(0, 0, cx - r, 1080, black)
    ui:rect(cx + r, 0, cx - r, 1080, black)
    -- Dicker Ring deckt die Ecken ab, ein weicher den Rand
    ui:ring(cx, 540, r + 190, 380, 1, black)
    ui:ring(cx, 540, r - 6, 26, 1, { 0, 0, 0, 0.55 * k })
    local ink = { 0.01, 0.01, 0.01, 0.9 * k }
    ui:line(cx - r, 540, cx - 60, 540, 5, ink)
    ui:line(cx + 60, 540, cx + r, 540, 5, ink)
    ui:line(cx, 600, cx, 540 + r, 5, ink)
    ui:line(cx - 60, 540, cx + 60, 540, 1.6, ink)
    ui:line(cx, 480, cx, 600, 1.6, ink)
end

return P
