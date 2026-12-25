-- Sparks, dust and sounds. Everything here only shows, nothing decides.
local S = {}
S.gold = { 3.0, 1.7, 0.6, 1 }
S.ink = { 0.5, 1.4, 2.8, 1 }
S.red = { 3.0, 0.7, 0.6, 1 }
S.bone = { 0.95, 0.9, 0.75, 1 }

function S.sparks(at, count, color, speed)
    fx:burst({ kind = "sparks", pos = at, count = count, spread = speed or 3.5, size = 0.05, life = 0.6, drag = 3,
        color = color or S.gold })
end
function S.dust(at, count, spread)
    fx:burst({ kind = "dust", pos = at + v2(0, 0.1), count = count, spread = spread or 1.6, size = 0.10, life = 0.5,
        drag = 3, color = { 0.55, 0.55, 0.65, 0.55 } })
end
function S.sound(name, vol, pitch) audio:play(name, { vol = vol or 0.5, pitch = pitch or 1 }) end

-- A flash over the whole picture, as strong as the player allows
function S.flash(color, k, secs)
    k *= settings:get("access.flashes") / 100
    if k <= 0 then return end
    go(function()
        tween(secs or 0.5, function(t) canvas.look = { flash = { color[1], color[2], color[3], k * (1 - t) } } end)
    end)
end
-- The picture closes around a place, or opens from it. Waits, so call it in go()
function S.iris(at, close, secs)
    tween(secs or 0.45, function(k)
        canvas.look = { iris = smooth(if close then k else 1 - k), iris_at = { at.x, at.y + 0.8 } }
    end)
end

-- From a to b: direction and distance. Never divides by nothing
function S.way(a, b)
    local d = b - a
    local far = vector.magnitude(d)
    return if far > 0.001 then d / far else v2(0, -1), far
end

return S
