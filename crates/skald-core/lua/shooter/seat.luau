local arms = require("skald/arms")
local assist = require("skald/shooter/assist")
local hands = require("skald/shooter/hands")
local keys = require("skald/shooter/keys")
local ride = require("skald/shooter/ride")
local scope = require("skald/shooter/scope")
local shooter = require("skald/shooter")
local every, whole = input, cam

local function lens(fov, zoom) return math.deg(2 * math.atan(math.tan(math.rad(fov / 2)) / zoom)) end

return function()
    local P = {
        view = "first", yaw = 0, pitch = 0, fov = 64, held = false, side = 1,
        far = { 2.7, 0.46, 0.16 }, near = { 1.6, 0.55, 0.12 },
        keys = keys.names,
    }
    local me
    local moved = 0
    local cam, input = whole, every
    P.pane, P.cam, P.input = 1, cam, input

    local function down(k) return keys.down(input, k) end
    local function pressed(k) return keys.pressed(input, k) end
    P.down, P.pressed = down, pressed

    function P.zoom(s)
        local w = arms.now(s.arms)
        return if w then lerp(1, w.aim.zoom, smooth(s.arms.aim)) else 1
    end

    local function turn_view(s)
        local slow, ax, ay = assist.help(P, s, input)
        local a, k = s.arms, slow / P.zoom(s)
        local dx, dy = -input.look_x * k, -input.look_y * k
        local px, py = 0, 0
        if a.rx * dx < 0 then px = clamp(dx, -math.abs(a.rx), math.abs(a.rx)) end
        if dy < 0 then py = math.max(dy, -a.ry) end
        P.yaw, P.pitch = (P.yaw + dx - px + ax) % 360, clamp(P.pitch + dy - py + ay, -85, 85)
        P.turned = { dx, dy }
        return if px ~= 0 or py ~= 0 then { -px, -py } else nil
    end
    local function room(s)
        if s.ride then return s.ride.d.view, s.ride.d.view, s.ride.e end
        return P.far, P.near, nil
    end
    local function beside(s, head, yaw, side)
        local q = smooth(s.arms.aim)
        local far, near, own = room(s)
        local off, right = lerp(far[2], near[2], q) * side, dir_of(yaw - 90)
        local way = if off < 0 then -1 else 1
        local wall = world:ray(head, right * way, math.abs(off) + 0.2, own)
        if wall then off = way * math.max(0, wall.dist - 0.2) end
        return head + right * off
    end
    local function above(s)
        local far, near = room(s)
        return s:eye() + UP * lerp(far[3], near[3], smooth(s.arms.aim))
    end
    function P.through(s, yaw, pitch, side)
        local dir = shooter.ahead(yaw, pitch)
        local from = beside(s, above(s), yaw, side) + dir * 0.2
        local h = world:shoot({ from = from, dir = dir, range = 150, by = s.e, skip = ride.skip(s) })[1]
        local d = (if h then h.pos else from + dir * 150) - s:eye()
        if vector.magnitude(d) < 1.2 then return yaw, pitch end
        d = vector.normalize(d)
        return yaw_to(v3(), d), math.deg(math.asin(clamp(d.y, -1, 1)))
    end
    function P.command()
        local s = me
        if P.held or input.pointer_x and P.mouse ~= true then
            return { x = 0, y = 0, yaw = P.yaw, pitch = P.pitch }
        end
        local pull = turn_view(s)
        local yaw, pitch, a = P.yaw, P.pitch, s.arms
        if P.view ~= "first" then
            yaw, pitch = P.through(s, yaw + a.rx, pitch + a.ry, P.side)
            yaw, pitch = yaw - a.rx, pitch - a.ry
        end
        s.command_x = input.x
        local c = keys.read(input, s, yaw, pitch)
        c.pull = pull
        return c
    end

    local function arm(s)
        if s.hands then
            s.hands:remove()
            s.hands = nil
        end
        P.drove = ride.drives(s)
        if s.first and not shooter.quiet and not P.drove then s.hands = hands.new(s) end
    end
    function P.show(view)
        P.view = view
        local s = me
        s.first = view == "first" and not s:dead()
        P.cloak(s.first)
        arm(s)
        P.high = nil
        cam:cut()
    end
    function P.cloak(on)
        if me and me.e.alive then cam:hide(me.e, on) end
    end
    function P.sit(n, device)
        if me then P.cloak(false) end
        P.pane, cam, input = n, whole:view(n), device or every
        P.cam, P.input = cam, input
        if me and me.e.alive and not P.held then P.show(P.view) end
    end
    function P.leave()
        P.cloak(false)
        if me then me.seat = nil end
        if me and me.hands then
            me.hands:remove()
            me.hands = nil
        end
        me, P.me = nil, nil
    end
    function P.start(s, o)
        if me and me ~= s then P.leave() end
        me, P.me, s.seat = s, s, P
        if o.pane or o.input then P.sit(o.pane or 1, o.input) end
        P.yaw, P.pitch, P.held = s.e.yaw, 0, false
        P.fov = o.fov or P.fov
        s.command = P.command
        P.dip, P.dipping = 0, 0
        P.was, P.risen, P.dist, P.course = false, nil, nil, nil
        P.show(o.view or "first")
    end
    function P.rest(on)
        P.held = on
        if on then
            me.first = false
            P.cloak(false)
            if me.hands then
                me.hands:remove()
                me.hands = nil
            end
        else
            P.show(P.view)
        end
    end

    local function first(s, dt)
        local a = s.arms
        local pos = s:eye()
        local pace = if s.e.grounded and not s.ride then s:tempo() else 0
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
    end
    local function third(s, dt)
        local a = s.arms
        local q = smooth(a.aim)
        local yaw, pitch = P.yaw + a.rx, P.pitch + a.ry
        local dir = shooter.ahead(yaw, pitch)
        local right = dir_of(yaw - 90)
        if pressed("shoulder") then P.side = -P.side end
        P.shift = damp(P.shift or P.side, P.side, 9, dt)
        local head = above(s)
        P.high = if P.high and math.abs(P.high - head.y) < 1.5 then damp(P.high, head.y, 26, dt) else head.y
        head = v3(head.x, P.high, head.z)
        local from = beside(s, head, yaw, P.shift)
        local far, near, own = room(s)
        local want = lerp(far[1], near[1], q)
        local free = want
        for _, o in { v3(), right * 0.18, right * -0.18, UP * 0.15 } do
            local h = world:ray(from + o, -dir, want + 0.25, own)
            if h then free = math.min(free, math.max(h.dist - 0.25, 0.3)) end
        end
        P.dist = math.min(free, damp(P.dist or want, free, 5, dt))
        local pos = from - dir * P.dist
        cam.pos, cam.target, cam.roll = pos, pos + dir, damp(cam.roll, 0, 8, dt)
        cam.fov = lens(P.fov * 0.86, lerp(1, P.zoom(s), 0.6))
        cam.focus, cam.see_through = P.dist, 0
    end
    local function look(s, dt)
        if P.view == "first" then first(s, dt) else third(s, dt) end
        if s.hands then s.hands:update(dt, P.turned or { 0, 0 }) end
        P.turned = nil
    end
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
            P.yaw, P.pitch = P.risen or s.s.yaw, 0
            P.show(P.view)
        end
        if s.led and not (input.pointer_x and P.mouse ~= true) then
            local pull, a = turn_view(s), s.arms
            if pull then
                a.rx, a.ry = a.rx - pull[1], math.max(0, a.ry - pull[2])
            end
        end
        if pressed("view") then P.show(if P.view == "first" then "third" else "first") end
        local course = s.ride and s.ride.e.yaw
        if course and P.course then P.yaw = (P.yaw + clamp(wrap(course - P.course), -20, 20)) % 360 end
        P.course = course
        if ride.drives(s) ~= P.drove then arm(s) end
        local r = if P.view == "first" then s.ride else nil
        if r ~= P.within or P.pane ~= P.sat then
            if P.within and P.within.e.alive then P.within.car:sit(P.sat, false) end
            if r then r.car:sit(P.pane, true) end
            P.within, P.sat = r, P.pane
        end
        if s.ride then P.wait = dt else look(s, dt) end
    end
    function P.late()
        local s, dt = me, P.wait
        P.wait = nil
        if dt and s and s.ride and s.ride.e.alive and s.e.alive and not P.held then look(s, dt) end
    end
    on("rise", function(n)
        if n.s == me then P.risen = n.s.s.yaw end
    end)
    on("land", function(n)
        if n.s == me then P.dipping -= clamp((n.secs or 0.3) * 2.2, 0.4, 1.8) end
    end)
    on("hurt", function(n)
        if n.s == me and n.amount > 0 then whole:view(P.pane):shake(clamp(n.amount / 90, 0.08, 0.4)) end
    end)

    function P.draw(wide, high) scope(me, wide, high) end

    return P
end
