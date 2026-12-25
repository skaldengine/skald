local moves = require("skald/camera/moves")
local C = { yaw = 0, pitch = 12, dist = 4.2, height = 1.45, side = 0.35, fov = 52, blend = 1, low = -25, high = 62 }
C.pos, C.target = cam.pos, cam.target
C.from, C.fresh, C.turn = nil, false, nil

if world.arrival or world.restored then
    local back = cam.pos - cam.target
    local far = vector.magnitude(back)
    if far > 0.01 then
        back = back / far
        C.yaw, C.pitch = yaw_to(v3(), -back), math.deg(math.asin(clamp(back.y, -1, 1)))
        C.smooth, C.now = cam.target + back * 3, math.max(far - 3, 0.6)
        C.fov = cam.fov
    end
end

function C.take_over(s, rest)
    C.from = moves.now()
    C.from.t, C.from.s, C.from.rest = 0, s or 1.2, rest or 0
    C.fresh = false
end
function C.face(how)
    if how == "hero" then
        C.turn = how
    elseif how == "shot" then
        local d = vector.normalize(cam.target - cam.pos)
        C.turn = { yaw_to(v3(), d), -math.deg(math.asin(clamp(d.y, -1, 1))) }
    end
end
function C.turned(e)
    local w = C.turn
    C.turn = nil
    if type(w) == "table" then return w[1], w[2] end
    if w and type(e) == "userdata" and e.alive then return e.yaw, nil end
    return nil, nil
end

function C.follow(e, lock, dt)
    if C.held or not e.alive then return end
    if C.turn then
        local yaw, pitch = C.turned(e)
        C.yaw, C.pitch = yaw or C.yaw, pitch or C.pitch
    end
    C.yaw = C.yaw - input.look_x
    C.pitch = clamp(C.pitch + input.look_y, C.low, C.high)
    local head = e.smooth_pos + UP * C.height * e.scale
    local want = C.dist
    if lock and lock.alive then
        local d = dist(e.pos, lock.pos)
        local target_yaw = yaw_to(e.pos, lock.pos)
        C.yaw = C.yaw + wrap(target_yaw - C.yaw) * (1 - math.exp(-7 * dt))
        C.pitch = damp(C.pitch, 9 + clamp(5 - d, 0, 5) * 1.6, 4, dt)
        want = C.dist + clamp(d - 3, 0, 7) * 0.16
    end
    local r = math.rad(C.pitch)
    local back = dir_of(C.yaw) * -math.cos(r) + UP * math.sin(r)
    local right = vector.normalize(vector.cross(UP, back))
    local focus = head + right * C.side
    if lock and lock.alive then
        local l = lock.pos + UP * 1.5 * lock.scale
        focus = focus + (l - focus) * 0.16
    end
    if not C.smooth or vector.magnitude(C.smooth - focus) > 6 then C.smooth = focus end
    local s = C.smooth
    local k, ky = 1 - math.exp(-14 * dt), 1 - math.exp(-6 * dt)
    C.smooth = v3(lerp(s.x, focus.x, k), lerp(s.y, focus.y, ky), lerp(s.z, focus.z, k))
    local free = want
    for _, o in { v3(), right * 0.25, right * -0.25, UP * 0.2 } do
        local hit = world:ray(C.smooth + o, back, want + 0.3)
        if hit then free = math.min(free, math.max(hit.dist - 0.3, 0.6)) end
    end
    C.now = math.min(free, damp(C.now or want, free, if free < (C.now or want) then 30 else 3, dt))
    local pos = C.smooth + back * C.now
    local floor = world:ground(pos.x, pos.z) + 0.25
    if pos.y < floor then pos = v3(pos.x, floor, pos.z) end
    local aim = C.smooth - back * 3
    local p = { pos = pos, target = aim, fov = C.fov, roll = 0, focus = vector.magnitude(head - pos) }
    if C.from then
        local over
        p, over = moves.back(C.from, p, dt)
        if over then C.from = nil end
    end
    if C.fresh then
        C.fresh = false
        cam:cut()
    end
    moves.show(p)
    cam.see_through = p.focus
end

function C.shot(s)
    if s.cut ~= false and not s.blend then cam:cut() end
    cam.see_through = 0
    local f, start, t = moves.line(s), moves.now(), 0
    repeat
        local p = f.at(t)
        if s.blend and t < s.blend then p = moves.mix(start, p, smooth(t / s.blend)) end
        moves.show(p)
        t += wait_real(0)
    until t >= s.time or C.skip
    cam.aperture = 0
end

function C.fly(keys, o)
    o = o or {}
    local f = moves.flight(keys, o)
    if o.cut ~= false then cam:cut() end
    cam.see_through = 0
    local t, last = o.start or 0, -1
    repeat
        C.time = t
        moves.show(f.at(t))
        f.side(t, last)
        last = t
        t += wait_real(0)
    until t >= f.secs or C.skip
    cam.aperture = 0
end

return C
