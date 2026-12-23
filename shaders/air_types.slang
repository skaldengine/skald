// Was die Shader über Luft, Wolken und Wetter wissen. Gegenstück: crates/skald-render/src/frame/weather/data.rs
#pragma once

/// Einzelne Teile, jeder nur an, wenn die Szene ihn braucht
static const uint AIR_SKY = 1; // berechnete Atmosphäre statt der Farben aus [env]
static const uint AIR_CLOUDS = 2; // Wolken als Volumen
static const uint AIR_WEATHER = 4; // Nässe, Schnee und Schutz unter Dächern
static const uint AIR_SOIL = 8; // Höhenkarte mit Mulden vorhanden

struct Air {
    uint on;
    uint trans, multi, view; // Tabellen: Durchlässigkeit, Mehrfachstreuung, Himmel ringsum
    uint aerial, clouds, cloud_info, pano; // Ferne je Bildpunkt, Wolken im Bild, ihre Tiefe, Wolken ringsum
    uint cloud_shade, noise, fine, plan; // Wolkenschatten, Rauschwürfel grob und fein, Lageplan der Wolken
    uint roof, roof_far, soil, pad0; // höchste Fläche über jedem Ort nah und fern, Boden mit Mulden
    float3 sun_dir; // die wahre Sonne, auch wenn der Mond scheint
    float haze;
    float3 sun_light; // vor dem Eintritt in die Luft
    float ozone;
    float3 moon_dir;
    float moon_age; // 0 Neumond, .5 Vollmond
    float3 moon_light;
    float stars;
    float3 key_light; // was die Szene beleuchtet, vor dem Eintritt in die Luft
    float altitude; // Meter über dem Meer bei y = 0
    float3 star_x; // Achsen des Sternenhimmels in der Welt
    float night;
    float3 star_y;
    float glow; // Eigenlicht des Nachthimmels
    float3 star_z;
    float moon_size;
    float4 cloud_a; // vor der Front: Bedeckung, Art, Dichte, Schleierwolken
    float4 cloud_b; // hinter ihr
    float3 front; // Richtung in der Ebene, Lage darauf
    float front_width;
    float cloud_low, cloud_high;
    float2 cloud_drift;
    float2 cloud_move; // m/s
    float2 shade_center;
    float shade_size, bank_y;
    float bank_h, bank; // Nebelbank: Dicke, Dichte
    float lens, gust;
    float3 flash_pos;
    float flash;
    float3 flash_color;
    float bow; // Regenbogen
    float rain, snow, hail, sand;
    float wet, pool, snow_depth, snow_line;
    float autumn, drip, key_y, melt; // key_y: wahre Höhe des Schlüssellichts, Sinus. f->sun_dir bleibt über dem Horizont
    float2 wind; // m/s
    float2 drift; // Weg des Windes seit Beginn
    float3 rain_dir;
    float rain_speed;
    float3 rain_path; // so weit ist der Regen gefallen, läuft um
    float roof_size;
    float roof_far_size;
    float soil_scale;
    float2 soil_corner;
    float3 sand_color;
    float pad1;
    float3 snow_path; // dasselbe für Flocken
    float pad2;
    float2 cloud_lean; // so weit eilen die Spitzen der Wolken ihrem Fuß voraus (m)
    float2 pad3;
};
