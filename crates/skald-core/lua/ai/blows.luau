local B = { harmless = {} }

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
    end
end
function B.told()
    local all = {}
    for text in B.harmless do
        table.insert(all, text)
    end
    return all
end

return B
