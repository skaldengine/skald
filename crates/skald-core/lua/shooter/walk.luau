-- Gehen eines Schützen: strafen, rennen, schleichen, springen, Stöße und Sprünge aus Fähigkeiten.
-- Rechnet nur mit Zustand, Befehl und Zeit, damit eine Vorhersage dasselbe ergibt.
local W = {}
local shooter

function W.setup(m) shooter = m end

function W.push(s, v)
    s.s.push += flat(v)
    if v.y > 0.6 then s.e.jump = math.max(v.y, if s.e.grounded then 0 else s.e.jump) end
end
-- Tempo gerade jetzt, m/s
function W.pace(s, c)
    local a, w = s.arms, shooter.arms.now(s.arms)
    local st = s.s
    local fast = c.run and c.y > 0.3 and st.duck < 0.3 and a.aim < 0.2 and not c.fire and a.reload <= 0
    st.runs = fast or false
    local v = if fast then s.run else s.speed
    v = lerp(v, s.sneak, st.duck)
    if c.sneak then v = math.min(v, s.sneak) end
    if w then v *= w.speed * lerp(1, w.aim.speed, a.aim) end
    -- Rückwärts ist niemand schnell
    if c.y < -0.1 then v *= 0.8 end
    return s.u:stat("speed", v) * s.u:pace()
end
function W.step(s, c, dt)
    local e, st = s.e, s.s
    st.duck = clamp(st.duck + (if c.crouch then dt else -dt) / 0.18, 0, 1)
    local x, y = c.x or 0, c.y or 0
    local len = math.sqrt(x * x + y * y)
    if len > 1 then
        x, y = x / len, y / len
    end
    local way = dir_of(st.yaw) * y + dir_of(st.yaw - 90) * x
    local v = way * W.pace(s, c)
    if s.u:has("root") or s.u:has("stun") then v = v3() end
    local d = s.u.s.dash
    if d then
        v = d.vel
        if d.up > 0 and not d.risen then
            d.risen = true
            e.jump = d.up
        end
    elseif c.jump and not st.leapt and e.grounded and not s.u:has("root") then
        e.jump = s.jump
        st.duck = 0
        emit("leap", { s = s })
    end
    st.leapt = c.jump or false
    if not e.grounded and not d then
        -- In der Luft bleibt der Schwung, gelenkt wird nur ein wenig
        local now = flat(e.vel)
        v = now + (v - now) * math.min(1, 3.2 * dt)
        st.air = (st.air or 0) + dt
    else
        if (st.air or 0) > 0.25 then emit("land", { s = s, secs = st.air }) end
        st.air = 0
    end
    e.vel = v + st.push
    local k = math.exp(-(if e.grounded then 7 else 1.5) * dt)
    st.push = if vector.magnitude(st.push) < 0.05 then v3() else st.push * k
    W.face(s, way * len, dt)
end
-- Der Körper folgt dem Blick, stehend erst ab einem Winkel, damit die Füße nicht rutschen
function W.face(s, way, dt)
    local e, st = s.e, s.s
    local off = wrap(st.yaw - e.yaw)
    local moving = vector.magnitude(way) > 0.1
    if moving or math.abs(off) > 55 or s.arms.aim > 0.3 or st.turning then
        st.turning = not moving and math.abs(off) > 4
        turn(e, st.yaw, if moving then 720 else 420, dt)
    end
end

return W
