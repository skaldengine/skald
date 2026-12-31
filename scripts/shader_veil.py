from shader_host import STEPS, numbers

VEILS = ("a gap in the high clouds", "empty places among high clouds", "how thick high clouds are")
STEP = 62


def longest(line):
    most = run = 0
    for v in line:
        run = run + 1 if v < 1 / 255 else 0
        most = max(most, run)
    return most * STEP


def veil():
    gap, empty, thick = numbers("veil", len(VEILS))
    now, then = (longest([r[k] for r in gap]) for k in (0, 1))
    print(f"{VEILS[0]:31} empty for {now} m at a stretch, cut off at an edge {then} m")
    wrong = [f"{VEILS[0]}: it is cut off, nothing for {now} m"] if now > 300 else []
    now, then = (sum(r[k] for r in empty) / STEPS for k in (0, 1))
    print(f"{VEILS[1]:31} {now:.1%} of the sky, cut off at an edge {then:.1%}")
    if now > 0.01:
        wrong.append(f"{VEILS[1]}: {now:.1%} of the sky, so gaps end at an edge instead of in single fibres")
    now, then = (sum(r[k] for r in thick) / STEPS for k in (0, 1))
    print(f"{VEILS[2]:31} {now:.3f} in the mean, cut off at an edge {then:.3f}")
    if abs(now / then - 1) > 0.04:
        wrong.append(f"{VEILS[2]}: {now / then:.2f} times as thick as with gaps cut off at an edge")
    return wrong
