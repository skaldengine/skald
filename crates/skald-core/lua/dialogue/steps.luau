-- Die Befehle, in die eine .talk-Datei übersetzt ist: Sprünge, Bedingungen, Wechselzeilen, Antworten.
local logic = require("skald/logic")
local subtitles = require("skald/subtitles")
local view = require("skald/dialogue/camera")
local stage = require("skald/dialogue/stage")
local choices = require("skald/dialogue/choices")
local say = require("skald/dialogue/line")
local D = require("skald/dialogue/core")

local do_op = {}
local function jump(t, file, pc)
    t.file, t.talk, t.pc = file, D.talk_of(file), pc
end
function do_op.line(t, op) say(t, op) end
function do_op.run(t, op) logic.run(op.code, `dialogue/{t.file}.talk, line {op.at}`) end
function do_op.jump(t, op) t.pc = op.to end
function do_op.away(t, op) jump(t, op.file, D.node_of(D.talk_of(op.file), op.node)) end
function do_op.call(t, op)
    table.insert(t.stack, { file = t.file, pc = t.pc })
    if op.file then do_op.away(t, op) else t.pc = op.to end
end
-- Kam niemand mit `-> knoten ->` hierher, geht es einfach weiter
local function back(t)
    local s = table.remove(t.stack)
    if s then jump(t, s.file, s.pc) end
    return s ~= nil
end
function do_op.back(t) back(t) end
-- Am Ende eines aufgerufenen Knotens geht es zurück, sonst ist Schluss
do_op.stop = back
function do_op.test(t, op)
    if not logic.check(op.code, `dialogue/{t.file}.talk, line {op.at}`) then t.pc = op.to end
end
function do_op.node(t, op)
    local k = t.file .. "/" .. op.name
    D.memory.seen[k] = (D.memory.seen[k] or 0) + 1
    D.remember()
end
function do_op.vary(t, op)
    local k, n = t.file .. "/" .. op.id, #op.list
    local last = D.memory.turn[k] or 0
    local i
    if op.mode == "random" then
        i = if n < 2 then 1 else math.random(n - 1)
        if n > 1 and i >= last and last > 0 then i += 1 end
    elseif op.mode == "cycle" then
        i = last % n + 1
    else
        i = math.min(last + 1, n)
    end
    D.memory.turn[k] = i
    D.remember()
    t.pc = op.list[i]
end
function do_op.stage(t, op)
    if op.name == "cam" then
        local a = if op.args[2] then stage.thing(op.args[2]) else t.last or t.with
        local b = if op.args[3] then stage.thing(op.args[3]) elseif a ~= t.with then t.with else t.last
        if t.camera and a then view.show(op.args[1], a, b or a, nil, 5) end
        return
    end
    stage.run(op, t.talk, t)
end
function do_op.choose(t, op)
    local list = {}
    for _, c in op.list do
        local id = t.file .. "/" .. c.id
        local old = D.memory.picked[id]
        local where = `dialogue/{t.file}.talk, line {c.at}`
        if (c.sticky or not old) and (not c.cond or logic.check(c.cond, where)) then
            local text = tr("talk." .. t.file .. "." .. c.key, logic.lookup, c.text)
            table.insert(list, { text = text, old = old ~= nil, choice = c, id = id })
        end
    end
    if #list == 0 then
        t.pc = op.after
        return
    end
    t.choosing = t.pc - 1
    stage.fast = false
    if t.camera and t.last and t.with and t.last ~= t.with then
        local s = view.current()
        if not s or s.a ~= t.last or s.kind == "close" then view.show("over", t.last, t.with, nil, 14) end
    end
    local display = D.display or subtitles
    if display.ask then display.ask(true) else display.clear() end
    local i = choices.ask(list, op.timer, t)
    if display.ask then display.ask(false) end
    t.choosing = nil
    if t.stopped then return end
    if not i then
        t.pc = op.late or op.after
        return
    end
    local got = list[i]
    D.memory.picked[got.id] = true
    D.remember()
    D.note({ who = D.hero(), name = D.name(D.hero()), text = got.text, choice = true })
    emit("choice", { text = got.text, key = got.choice.key, talk = t.file })
    t.pc = got.choice.to
    if got.choice.say then
        t.resume = t.pc
        say(t, got.choice.say)
        t.resume = nil
    end
end

-- Einen Schritt weiter. false: das Gespräch ist zu Ende
return function(t)
    local op = t.talk.ops[t.pc]
    if not op then return false end
    -- Wer inzwischen aus der Welt ist, hört nicht mehr zu
    if t.last and not t.last.alive then t.last = nil end
    if t.with and not t.with.alive then t.with = nil end
    t.pc += 1
    return do_op[op.op](t, op) ~= false
end
