-- Stimme und Gesicht. Aufnahmen heißen wie der Schlüssel ihrer Zeile: voice/<sprache>/<gespräch>/<schlüssel>.ogg.
-- Wer ein Gesicht hat, bewegt die Lippen dazu, ohne Aufnahme allein nach dem Text.
local V = { volume = 1, turn = 0 } -- turn: die wievielte Zeile gerade gesprochen wird
local last = nil -- wer zuletzt sprach
local worn = {} -- Nummer der Figur → Stimmungen ihrer letzten Zeile

local function being(e) return type(e) == "userdata" and e.alive end
-- Spricht die Zeile. Gibt die Länge der Aufnahme zurück, nil = keine da. secs: so lange steht sie ohne Aufnahme,
-- flat: aus der Mitte statt vom Ort der Figur
function V.say(e, key, text, secs, flat)
    V.turn += 1
    local there = being(e)
    local long = audio:voice(key, if there and not flat then e.pos + UP * 1.6 * e.scale else nil, V.volume)
    if there then
        -- Auszeichnungen wie <b> spricht niemand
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
-- Stimmung: angry, sad, happy, afraid, surprised, calm … false = dafür hat das Gesicht keinen Ausdruck
function V.express(e, mood, strength, secs)
    return being(e) and (pcall(function() e:express(mood, strength or 0.7, secs or 0.4) end))
end
-- Stimmungen einer Zeile. Was die letzte im Gesicht hinterließ, geht. Zurück kommen die Wörter ohne Ausdruck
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
