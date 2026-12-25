-- Sparks, dust and sounds. Everything here only shows, nothing decides.
local S = {}
S.gold = { 3.0, 1.6, 0.6, 1 }
S.blue = { 0.6, 2.0, 2.8, 1 }
S.red = { 3.0, 0.7, 0.6, 1 }
S.violet = { 2.2, 0.9, 2.8, 1 }

function S.sparks(at, count, color, speed)
    fx:burst({ kind = "sparks", pos = at, count = count, spread = speed or 4, size = 0.05, life = 0.7, gravity = 2,
        drag = 2, color = color or S.gold })
end
function S.dust(at, count, spread)
    fx:burst({ kind = "dust", pos = at, count = count, area = v3(0.35, 0.05, 0), vel = v2(0, 0.7),
        spread = spread or 1, size = 0.10, life = 0.5, drag = 3, color = { 0.45, 0.45, 0.65, 0.5 } })
end
function S.sound(name, vol, pitch) audio:play(name, { vol = vol or 0.5, pitch = pitch or 1 }) end

-- Do two rectangles touch? Both are given by the middle of their lower edge, like everything that stands, and a size
function S.touch(a, a_size, b, b_size)
    return math.abs(a.x - b.x) * 2 < a_size.x + b_size.x and a.y < b.y + b_size.y and b.y < a.y + a_size.y
end

-- Black over everything, which fades by itself. Hides the jump of the camera from room to room
local dark = 0
function S.blink(k) dark = k or 1 end
function S.tick(dt) dark = math.max(dark - dt * 4, 0) end
function S.draw()
    if dark > 0 then ui:rect(0, 0, ui.width, 1080, { 0, 0, 0, smooth(math.min(dark * 1.4, 1)) }) end
end

return S
