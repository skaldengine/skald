local B = { harmless = {}, lands = false }

function B.look(e, attacks)
    for _, a in attacks or {} do
        if a.act or not a.clip or (a.damage or 0) <= 0 then continue end
        local there, events = pcall(e.events, e, a.clip)
        if not there then continue end
        local lands = false
        for _, ev in events do
            lands = lands or ev.name == "on"
        end
        if not lands then
            local who = if e.name ~= "" then e.name else "somebody"
            local text = `{who}: the attack '{a.clip}' never hits, because its clip has no event "on". `
            local way = 'Add to the clip: event = [{ t = 0.2, name = "on" }, { t = 0.4, name = "off" }]'
            B.harmless[text .. way] = true
        end
        B.lands = B.lands or lands
    end
end
function B.mortals()
    local all = {}
    if not B.lands then return all end
    for _, part in require("skald/parts").all("health") do
        table.insert(all, part.e.id)
    end
    return all
end
function B.told()
    local all = {}
    for text in B.harmless do
        table.insert(all, text)
    end
    return all
end

return B
