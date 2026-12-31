from shader_host import STEPS, numbers


def grass():
    wrong, (levels, rows) = [], numbers("fray", 2)
    share, solid = [r[0] for r in levels], [r[1] for r in rows]
    print(f"{'grass cut into blades':29} covers {min(share):.3f} to {max(share):.3f} of the card it stands for")
    print(f"{'one blade of a wide card':29}", *(f"{h} %: {solid[h]:.2f} wide" for h in (0, 25, 50, 75, 100)))
    if abs(share[0] - 1) > 1e-6:
        wrong.append(f"a card that is not cut loses {1 - share[0]:.1%} of its area")
    if max(abs(s - 1) for s in share) > 0.03:
        wrong.append(f"grass far away covers {min(share):.2f} to {max(share):.2f} times what it covers uncut")
    if max(solid[STEPS // 4 :]) > 0.5:
        wrong.append(f"a card of grass still has a piece of {max(solid[STEPS // 4:]):.2f} of its width without a gap")
    return wrong
