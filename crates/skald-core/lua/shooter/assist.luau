-- Zielhilfe für den Stick (Einstellung access.aim_assist, 0 bis 100): Über einem Gegner dreht er langsamer, und wer
-- geht oder dreht, dessen Blick folgt dem Gegner ein Stück. Wer nichts tut, dem hilft sie nicht. Sie kennt niemanden,
-- den der Server verbirgt, und eine Maus bleibt, wie sie ist.
local ride = require("skald/shooter/ride")
local shooter = require("skald/shooter")
local A = {
    -- Bei voller Hilfe: so viel langsamer, so viel von der Bewegung des Gegners mit, höchstens Grad je Bild
    slow = 0.55, follow = 0.45, most = 3,
    -- So weit und so breit in Metern
    range = 60, width = 0.5,
}

local function target(s)
    local hits = world:shoot({
        from = s:eye(), dir = s:aim(), range = A.range, by = s.e, skip = ride.skip(s), width = A.width,
    })
    for _, h in hits do
        local t = h.zone and shooter.of(h.entity)
        if t and not t:dead() and not t.e.net.hidden and (t.team == "" or t.team ~= s.team) then return t end
    end
    return nil
end
-- `seat`: merkt sich in `aid`, wo der Gegner zuletzt war. Gibt zurück, womit die Drehung malgenommen wird, und die
-- Grade, um die sich der Blick mitdreht, zur Seite und nach oben
function A.help(seat, s, input)
    local k = if input.pad then settings:get("access.aim_assist") else 0
    local was = seat.aid
    seat.aid = nil
    if type(k) ~= "number" or k <= 0 then return 1, 0, 0 end
    local t = target(s)
    if not t then return 1, 0, 0 end
    k /= 100
    local eye = s:eye()
    local at = t.e.smooth_pos + v3(0, 1.2, 0)
    local way = at - eye
    local yaw = yaw_to(eye, at)
    local pitch = math.deg(math.asin(clamp(way.y / math.max(vector.magnitude(way), 0.1), -1, 1)))
    seat.aid = { t = t, yaw = yaw, pitch = pitch }
    local busy = math.abs(input.x) + math.abs(input.y) + math.abs(input.look_x) + math.abs(input.look_y) > 0.05
    if not was or was.t ~= t or not busy then return 1 - A.slow * k, 0, 0 end
    local part = A.follow * k
    return 1 - A.slow * k, clamp(wrap(yaw - was.yaw), -A.most, A.most) * part,
        clamp(pitch - was.pitch, -A.most, A.most) * part
end

return A
