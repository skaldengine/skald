local V = { volume = 1, turn = 0 }
local last = nil
local worn = {}

local function being(e) return type(e) == "userdata" and e.alive end
function V.say(e, key, text, secs, flat)
    V.turn += 1
    local there = being(e)
    local long = audio:voice(key, if there and not flat then e.pos + UP * 1.6 * e.scale else nil, V.volume)
    if there then
        e:say(key, { text = string.gsub(text, "<[^>]*>", ""), time = long or secs, sound = false })
        last = e
    end
    return long
end
function V.stop()
    audio:voice_stop()
    if last and last.alive then last:hush() end
    last = nil
end
function V.express(e, mood, strength, secs)
    return being(e) and (pcall(function() e:express(mood, strength or 0.7, secs or 0.4) end))
end
function V.feel(e, moods)
    if not being(e) then return moods end
    for _, m in worn[e.id] or {} do
        V.express(e, m, 0, 0.8)
    end
    local rest, face = {}, {}
    for _, m in moods do
        table.insert(if V.express(e, m) then face else rest, m)
    end
    worn[e.id] = face
    return rest
end

return V
