-- scene: start
-- time: 180
-- Bot for `skald test`: plays every song. It leaves out a note now and then and is a little early or late, like people.
local phase = require("skald/phase")
local play = require("play")
local SONGS = #data("songs").song
local down, seen, count, done = {}, {}, 0, 0

on("phase", function(ev)
    if ev.name ~= "over" then return end
    if play.spirit <= 0 then
        fail(`'{store.song}' broke off after {count} notes`)
    elseif play.share() < 0.75 then
        fail(`only {math.floor(play.share() * 100)} % of what is possible: {table.concat(play.counts, ", ")}`)
    else
        done += 1
        if done == SONGS then pass(`{done} songs played, the last one with {play.points} points`) end
    end
end)
return function(dt)
    local out = {}
    if phase.is("over") and phase.now.t > 2.6 then return { use = phase.now.t % 0.4 < 0.1 } end
    if not phase.is("play") or not play.song then return out end
    for _, n in play.song:ahead(1) do
        -- Between 40 ms early and 40 ms late, always the same for the same note
        local off = ((count * 7) % 9 - 4) * 0.01
        if seen[n] or play.song:secs(n.at) > off then continue end
        seen[n] = true
        count += 1
        if count % 23 ~= 0 then down[n.lane] = 2 end
    end
    for lane, frames in down do
        if frames > 0 then out[`lane{lane}`] = true end
        down[lane] = frames - 1
    end
    return out
end
