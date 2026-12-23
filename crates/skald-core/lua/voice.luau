-- Stimme und Gesicht. Aufnahmen heißen wie der Schlüssel ihrer Zeile: voice/<sprache>/<gespräch>/<schlüssel>.ogg.
-- Hat die Figur ein Gesicht (say, express), bewegt es sich dazu, sonst passiert nur der Ton.
local V = { volume = 1 }

-- Kann dieses Ding das? Einmal gefragt, dann gemerkt
local can = {}
local function able(e, what)
    if type(e) ~= "userdata" then return false end
    if can[what] == nil then
        local ok, f = pcall(function() return e[what] end)
        can[what] = ok and f ~= nil
    end
    return can[what]
end
-- Spricht die Zeile. Gibt die Länge der Aufnahme zurück, nil = keine da. Dann bewegt sich der Mund `time` Sekunden
-- lang zum Text. Wer kein Gesicht hat, bleibt einfach still
function V.say(e, key, text, time)
    local secs = audio:voice(key, if type(e) == "userdata" then e.pos + UP * 1.6 * e.scale else nil, V.volume)
    if able(e, "say") then
        local plain = string.gsub(text, "<[^>]*>", "")
        pcall(function() e:say("line " .. key, { text = plain, time = secs or time }) end)
    end
    return secs
end
function V.hush(e)
    if able(e, "hush") then pcall(function() e:hush() end) end
end
function V.stop() audio:voice_stop() end
-- Miene der letzten Zeile loslassen
function V.relax(e)
    if able(e, "express") then pcall(function() e:express(nil, 0, 0.6) end) end
end
-- Stimmung: angry, sad, happy, afraid, surprised, calm …
function V.express(e, mood, strength, secs)
    if not able(e, "express") then return false end
    return (pcall(function() e:express(mood, strength or 0.6, secs or 0.4) end))
end

return V
